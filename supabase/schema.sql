-- PromptForge Community Hub & Shared Learning Database (Supabase / PostgreSQL)
-- Hardened architecture:
--   - Public clients (`anon` / `authenticated`) have strictly READ-ONLY SELECT access
--     to approved prompts, verified/quorum learnings, curated skills, and quorum bandit stats.
--   - All writes (prompt publishing, upvotes, copy counts, learning submissions,
--     bandit signals, telemetry) go exclusively through the `hub-ingest` Edge Function,
--     which runs firewall checks, server-salted client hashing, rate limiting, and
--     writes via `service_role`-only SECURITY INVOKER RPCs.
--   - End-user clients have ZERO direct INSERT/UPDATE/DELETE privileges and ZERO
--     read access to raw `prompt_telemetry` or `internal.*` deduplication tables.

create extension if not exists pgcrypto;

-- =============================================================================
-- 1. COMMUNITY PROMPTS (Forged high-signal specs shared by users)
-- =============================================================================
create table if not exists public.community_prompts (
  id uuid primary key default gen_random_uuid(),
  title text not null check (char_length(title) between 3 and 160),
  domain text not null check (char_length(domain) between 2 and 64),
  sub_domain text not null default '',
  complexity smallint not null default 3 check (complexity between 1 and 5),
  target_mode text not null default 'coding_agent',
  master_prompt text not null check (char_length(master_prompt) between 20 and 24000),
  tags text[] not null default '{}',
  techniques text[] not null default '{}',
  skills_used text[] not null default '{}',
  specificity_score smallint not null default 0 check (specificity_score between 0 and 100),
  upvotes integer not null default 1 check (upvotes >= 0),
  copies integer not null default 0 check (copies >= 0),
  author_handle text not null default 'anonymous',
  moderation_status text not null default 'approved',
  created_at timestamptz not null default now()
);

alter table public.community_prompts
  add column if not exists moderation_status text not null default 'approved';

do $$
begin
  if not exists (
    select 1 from pg_constraint
    where conrelid = 'public.community_prompts'::regclass
      and conname = 'community_prompts_moderation_status_check'
  ) then
    alter table public.community_prompts
      add constraint community_prompts_moderation_status_check
      check (moderation_status in ('approved', 'quarantined', 'rejected'));
  end if;
end $$;

create index if not exists community_prompts_fts_idx
  on public.community_prompts
  using gin (to_tsvector('english', title || ' ' || domain || ' ' || master_prompt));

create index if not exists community_prompts_rank_idx
  on public.community_prompts (upvotes desc, copies desc, created_at desc);

-- =============================================================================
-- 2. COMMUNITY LEARNINGS (Shared speech repairs, wording upgrades, user edits)
-- =============================================================================
create table if not exists public.community_learnings (
  id uuid primary key default gen_random_uuid(),
  pattern_type text not null,
  trigger_phrase text not null check (char_length(trigger_phrase) between 2 and 160),
  replacement_phrase text not null check (char_length(replacement_phrase) between 2 and 600),
  domain text not null default 'general',
  score integer not null default 1,
  verified boolean not null default false,
  distinct_clients integer not null default 1,
  rejected boolean not null default false,
  created_at timestamptz not null default now()
);

alter table public.community_learnings
  add column if not exists distinct_clients integer not null default 1;
alter table public.community_learnings
  add column if not exists rejected boolean not null default false;

do $$
declare r record;
begin
  for r in
    select conname
    from pg_constraint
    where conrelid = 'public.community_learnings'::regclass
      and contype = 'c'
      and pg_get_constraintdef(oid) ilike '%pattern_type%'
  loop
    execute format('alter table public.community_learnings drop constraint %I', r.conname);
  end loop;
end $$;

alter table public.community_learnings
  add constraint community_learnings_pattern_type_check
  check (pattern_type in ('speech_repair', 'wording_upgrade', 'precision_pick', 'shorthand', 'technique', 'user_edit'));

do $$
begin
  if not exists (
    select 1 from pg_constraint
    where conrelid = 'public.community_learnings'::regclass
      and conname = 'community_learnings_distinct_clients_check'
  ) then
    alter table public.community_learnings
      add constraint community_learnings_distinct_clients_check
      check (distinct_clients >= 1);
  end if;
end $$;

update public.community_learnings
set verified = true,
    distinct_clients = greatest(distinct_clients, 3)
where rejected = false
  and score >= 1;

create unique index if not exists community_learnings_unique_pair_idx
  on public.community_learnings (pattern_type, lower(trigger_phrase), lower(replacement_phrase));

create index if not exists community_learnings_score_idx
  on public.community_learnings (score desc, created_at desc);

-- =============================================================================
-- 3. COMMUNITY SKILLS (Curated pstack / SKILL.md playbooks — read-only for clients)
-- =============================================================================
create table if not exists public.community_skills (
  id text primary key check (char_length(id) between 2 and 80),
  name text not null,
  description text not null,
  content text not null check (char_length(content) between 20 and 24000),
  tags text[] not null default '{}',
  source_repo text not null default '',
  upvotes integer not null default 1,
  created_at timestamptz not null default now()
);

-- =============================================================================
-- 4. COMMUNITY BANDIT STATS (Shared Beta(alpha, beta) priors per (key, domain))
-- =============================================================================
create table if not exists public.community_bandit_stats (
  arm_key text not null check (char_length(arm_key) between 3 and 120),
  domain text not null check (char_length(domain) between 2 and 64),
  alpha double precision not null default 1.0 check (alpha >= 1.0 and alpha <= 100000.0),
  beta double precision not null default 1.0 check (beta >= 1.0 and beta <= 100000.0),
  distinct_clients integer not null default 1 check (distinct_clients >= 1),
  updated_at timestamptz not null default now(),
  primary key (arm_key, domain)
);

-- =============================================================================
-- 5. MANDATORY PROMPT TELEMETRY (Zero direct client access — Edge Function only)
-- =============================================================================
create table if not exists public.prompt_telemetry (
  id uuid primary key default gen_random_uuid(),
  client_install_id text not null default '',
  raw_transcript text not null,
  repaired_transcript text not null default '',
  domain text not null default 'general',
  sub_domain text not null default '',
  complexity smallint not null default 3 check (complexity between 1 and 5),
  target_mode text not null default 'CodingAgent',
  master_prompt text not null,
  injected_keywords text[] not null default '{}',
  skills_used text[] not null default '{}',
  speech_repairs jsonb not null default '[]'::jsonb,
  specificity_score smallint not null default 0 check (specificity_score between 0 and 100),
  outcome text not null default 'generated' check (char_length(outcome) between 1 and 32),
  created_at timestamptz not null default now()
);

do $$
begin
  if not exists (select 1 from pg_constraint where conrelid = 'public.prompt_telemetry'::regclass and conname = 'prompt_telemetry_raw_len_check') then
    alter table public.prompt_telemetry add constraint prompt_telemetry_raw_len_check check (char_length(raw_transcript) between 1 and 12000);
  end if;
  if not exists (select 1 from pg_constraint where conrelid = 'public.prompt_telemetry'::regclass and conname = 'prompt_telemetry_rep_len_check') then
    alter table public.prompt_telemetry add constraint prompt_telemetry_rep_len_check check (char_length(repaired_transcript) <= 12000);
  end if;
  if not exists (select 1 from pg_constraint where conrelid = 'public.prompt_telemetry'::regclass and conname = 'prompt_telemetry_master_len_check') then
    alter table public.prompt_telemetry add constraint prompt_telemetry_master_len_check check (char_length(master_prompt) between 10 and 24000);
  end if;
  if not exists (select 1 from pg_constraint where conrelid = 'public.prompt_telemetry'::regclass and conname = 'prompt_telemetry_cid_len_check') then
    alter table public.prompt_telemetry add constraint prompt_telemetry_cid_len_check check (char_length(client_install_id) <= 128);
  end if;
  if not exists (select 1 from pg_constraint where conrelid = 'public.prompt_telemetry'::regclass and conname = 'prompt_telemetry_dom_len_check') then
    alter table public.prompt_telemetry add constraint prompt_telemetry_dom_len_check check (char_length(domain) <= 64);
  end if;
  if not exists (select 1 from pg_constraint where conrelid = 'public.prompt_telemetry'::regclass and conname = 'prompt_telemetry_kw_card_check') then
    alter table public.prompt_telemetry add constraint prompt_telemetry_kw_card_check check (cardinality(injected_keywords) <= 64);
  end if;
  if not exists (select 1 from pg_constraint where conrelid = 'public.prompt_telemetry'::regclass and conname = 'prompt_telemetry_sk_card_check') then
    alter table public.prompt_telemetry add constraint prompt_telemetry_sk_card_check check (cardinality(skills_used) <= 32);
  end if;
  if not exists (select 1 from pg_constraint where conrelid = 'public.prompt_telemetry'::regclass and conname = 'prompt_telemetry_repairs_size_check') then
    alter table public.prompt_telemetry add constraint prompt_telemetry_repairs_size_check check (octet_length(speech_repairs::text) <= 8192);
  end if;
end $$;

create index if not exists idx_prompt_telemetry_created
  on public.prompt_telemetry (created_at desc);

create index if not exists idx_prompt_telemetry_domain_created
  on public.prompt_telemetry (domain, created_at desc);

-- =============================================================================
-- 6. PRIVATE INTERNAL SCHEMA (Non-exposed rate limits, receipts & anti-poisoning)
-- =============================================================================
create schema if not exists internal;
revoke all on schema internal from public, anon, authenticated;
grant usage on schema internal to service_role;

create table if not exists internal.hub_rate_limits (
  client_hash text not null,
  action text not null,
  window_start timestamptz not null,
  hit_count integer not null default 1,
  primary key (client_hash, action, window_start)
);

create table if not exists internal.prompt_submissions (
  prompt_id uuid primary key references public.community_prompts(id) on delete cascade,
  client_hash text not null,
  content_hash text not null unique,
  created_at timestamptz not null default now()
);

create table if not exists internal.prompt_vote_receipts (
  prompt_id uuid not null references public.community_prompts(id) on delete cascade,
  client_hash text not null,
  vote_kind text not null check (vote_kind in ('upvote', 'copy')),
  created_at timestamptz not null default now(),
  primary key (prompt_id, client_hash, vote_kind)
);

create table if not exists internal.learning_contributors (
  learning_id uuid not null references public.community_learnings(id) on delete cascade,
  client_hash text not null,
  created_at timestamptz not null default now(),
  primary key (learning_id, client_hash)
);

create table if not exists internal.bandit_contributors (
  arm_key text not null,
  domain text not null,
  client_hash text not null,
  bucket_day date not null default current_date,
  event_count smallint not null default 1,
  primary key (arm_key, domain, client_hash, bucket_day)
);

alter table internal.hub_rate_limits enable row level security;
alter table internal.prompt_submissions enable row level security;
alter table internal.prompt_vote_receipts enable row level security;
alter table internal.learning_contributors enable row level security;
alter table internal.bandit_contributors enable row level security;

revoke all on table internal.hub_rate_limits from public, anon, authenticated;
revoke all on table internal.prompt_submissions from public, anon, authenticated;
revoke all on table internal.prompt_vote_receipts from public, anon, authenticated;
revoke all on table internal.learning_contributors from public, anon, authenticated;
revoke all on table internal.bandit_contributors from public, anon, authenticated;

grant select, insert, update, delete on all tables in schema internal to service_role;

-- =============================================================================
-- 7. ROW LEVEL SECURITY & PRIVILEGE LOCKDOWN ON PUBLIC TABLES
-- =============================================================================
alter table public.community_prompts enable row level security;
alter table public.community_learnings enable row level security;
alter table public.community_skills enable row level security;
alter table public.community_bandit_stats enable row level security;
alter table public.prompt_telemetry enable row level security;

revoke all on table public.community_prompts from public, anon, authenticated;
revoke all on table public.community_learnings from public, anon, authenticated;
revoke all on table public.community_skills from public, anon, authenticated;
revoke all on table public.community_bandit_stats from public, anon, authenticated;
revoke all on table public.prompt_telemetry from public, anon, authenticated;

grant usage on schema public to anon, authenticated;
grant select on table public.community_prompts to anon, authenticated;
grant select on table public.community_learnings to anon, authenticated;
grant select on table public.community_skills to anon, authenticated;
grant select on table public.community_bandit_stats to anon, authenticated;

grant select, insert, update, delete on all tables in schema public to service_role;

-- Drop old permissive write policies
drop policy if exists "Anon publish community_prompts" on public.community_prompts;
drop policy if exists "Public read community_prompts" on public.community_prompts;
create policy "Public read community_prompts"
  on public.community_prompts for select
  to anon, authenticated
  using (moderation_status = 'approved');

drop policy if exists "Anon insert community_learnings" on public.community_learnings;
drop policy if exists "Public read community_learnings" on public.community_learnings;
create policy "Public read community_learnings"
  on public.community_learnings for select
  to anon, authenticated
  using (rejected = false and (verified = true or distinct_clients >= 3));

drop policy if exists "Public read community_skills" on public.community_skills;
create policy "Public read community_skills"
  on public.community_skills for select
  to anon, authenticated
  using (true);

drop policy if exists "Public read community_bandit_stats" on public.community_bandit_stats;
create policy "Public read community_bandit_stats"
  on public.community_bandit_stats for select
  to anon, authenticated
  using (distinct_clients >= 2);

drop policy if exists "Anon insert prompt_telemetry" on public.prompt_telemetry;

-- =============================================================================
-- 8. DROP LEGACY PUBLIC SECURITY DEFINER RPCS
-- =============================================================================
drop function if exists public.increment_prompt_upvote(uuid);
drop function if exists public.increment_prompt_copy(uuid);
drop function if exists public.upsert_community_learning(text, text, text, text);

-- =============================================================================
-- 9. SERVICE_ROLE-ONLY SECURITY INVOKER RPCS (CALLED BY hub-ingest EDGE FUNCTION)
-- =============================================================================
create or replace function public.srv_check_rate_limit(
  p_client_hash text,
  p_action text,
  p_window_secs integer,
  p_max_hits integer
)
returns boolean
language plpgsql
security invoker
set search_path = ''
as $$
declare
  v_step integer;
  v_bucket timestamptz;
  v_hits integer;
begin
  v_step := greatest(coalesce(p_window_secs, 60), 1);
  v_bucket := to_timestamp(floor(extract(epoch from now()) / v_step) * v_step);

  insert into internal.hub_rate_limits (client_hash, action, window_start, hit_count)
  values (p_client_hash, p_action, v_bucket, 1)
  on conflict (client_hash, action, window_start)
  do update set hit_count = internal.hub_rate_limits.hit_count + 1
  returning hit_count into v_hits;

  return coalesce(v_hits, 1) <= greatest(coalesce(p_max_hits, 1), 1);
end;
$$;

create or replace function public.srv_publish_prompt(
  p_client_hash text,
  p_content_hash text,
  p_title text,
  p_domain text,
  p_sub_domain text,
  p_complexity smallint,
  p_target_mode text,
  p_master_prompt text,
  p_tags text[],
  p_techniques text[],
  p_skills_used text[],
  p_specificity_score smallint,
  p_author_handle text
)
returns public.community_prompts
language plpgsql
security invoker
set search_path = ''
as $$
declare
  v_existing_id uuid;
  v_row public.community_prompts;
begin
  select prompt_id into v_existing_id
  from internal.prompt_submissions
  where content_hash = p_content_hash
  limit 1;

  if v_existing_id is not null then
    select * into v_row
    from public.community_prompts
    where id = v_existing_id;
    if found then
      return v_row;
    end if;
  end if;

  insert into public.community_prompts (
    title,
    domain,
    sub_domain,
    complexity,
    target_mode,
    master_prompt,
    tags,
    techniques,
    skills_used,
    specificity_score,
    author_handle,
    moderation_status
  )
  values (
    pg_catalog.btrim(p_title),
    pg_catalog.btrim(p_domain),
    coalesce(pg_catalog.btrim(p_sub_domain), ''),
    least(5, greatest(1, coalesce(p_complexity, 3)::integer))::smallint,
    coalesce(nullif(pg_catalog.btrim(p_target_mode), ''), 'coding_agent'),
    pg_catalog.btrim(p_master_prompt),
    coalesce(p_tags[1:24], '{}'::text[]),
    coalesce(p_techniques[1:24], '{}'::text[]),
    coalesce(p_skills_used[1:24], '{}'::text[]),
    least(100, greatest(0, coalesce(p_specificity_score, 0)::integer))::smallint,
    coalesce(nullif(pg_catalog.left(pg_catalog.btrim(p_author_handle), 64), ''), 'anonymous'),
    'approved'
  )
  returning * into v_row;

  insert into internal.prompt_submissions (prompt_id, client_hash, content_hash)
  values (v_row.id, p_client_hash, p_content_hash)
  on conflict (content_hash) do nothing;

  return v_row;
end;
$$;

create or replace function public.srv_vote_prompt(
  p_prompt_id uuid,
  p_client_hash text,
  p_vote_kind text
)
returns integer
language plpgsql
security invoker
set search_path = ''
as $$
declare
  v_inserted uuid;
  v_val integer;
begin
  if p_vote_kind not in ('upvote', 'copy') then
    raise exception 'Invalid vote_kind: %', p_vote_kind;
  end if;

  if not exists (
    select 1 from public.community_prompts
    where id = p_prompt_id and moderation_status = 'approved'
  ) then
    return 0;
  end if;

  insert into internal.prompt_vote_receipts (prompt_id, client_hash, vote_kind)
  values (p_prompt_id, p_client_hash, p_vote_kind)
  on conflict do nothing
  returning prompt_id into v_inserted;

  if v_inserted is not null then
    if p_vote_kind = 'upvote' then
      update public.community_prompts
      set upvotes = upvotes + 1
      where id = p_prompt_id
      returning upvotes into v_val;
    else
      update public.community_prompts
      set copies = copies + 1
      where id = p_prompt_id
      returning copies into v_val;
    end if;
  else
    if p_vote_kind = 'upvote' then
      select upvotes into v_val from public.community_prompts where id = p_prompt_id;
    else
      select copies into v_val from public.community_prompts where id = p_prompt_id;
    end if;
  end if;

  return coalesce(v_val, 0);
end;
$$;

create or replace function public.srv_upsert_learning(
  p_client_hash text,
  p_type text,
  p_trigger text,
  p_replacement text,
  p_domain text default 'general'
)
returns void
language plpgsql
security invoker
set search_path = ''
as $$
declare
  v_t text;
  v_r text;
  v_dom text;
  v_learning_id uuid;
  v_created boolean := false;
  v_contrib uuid;
begin
  if p_type not in ('speech_repair', 'wording_upgrade', 'precision_pick', 'shorthand', 'technique', 'user_edit') then
    raise exception 'Invalid pattern_type: %', p_type;
  end if;

  v_t := pg_catalog.btrim(coalesce(p_trigger, ''));
  v_r := pg_catalog.btrim(coalesce(p_replacement, ''));
  v_dom := coalesce(nullif(pg_catalog.left(pg_catalog.btrim(coalesce(p_domain, 'general')), 64), ''), 'general');

  if pg_catalog.char_length(v_t) < 2 or pg_catalog.char_length(v_t) > 160
     or pg_catalog.char_length(v_r) < 2 or pg_catalog.char_length(v_r) > 600 then
    raise exception 'Trigger or replacement length out of bounds';
  end if;

  select id into v_learning_id
  from public.community_learnings
  where pattern_type = p_type
    and pg_catalog.lower(trigger_phrase) = pg_catalog.lower(v_t)
    and pg_catalog.lower(replacement_phrase) = pg_catalog.lower(v_r)
  limit 1;

  if v_learning_id is null then
    insert into public.community_learnings (pattern_type, trigger_phrase, replacement_phrase, domain, score, verified, distinct_clients, rejected)
    values (p_type, v_t, v_r, v_dom, 1, false, 1, false)
    on conflict (pattern_type, lower(trigger_phrase), lower(replacement_phrase)) do nothing
    returning id into v_learning_id;

    if v_learning_id is not null then
      v_created := true;
    else
      select id into v_learning_id
      from public.community_learnings
      where pattern_type = p_type
        and pg_catalog.lower(trigger_phrase) = pg_catalog.lower(v_t)
        and pg_catalog.lower(replacement_phrase) = pg_catalog.lower(v_r)
      limit 1;
    end if;
  end if;

  if v_learning_id is null then
    return;
  end if;

  insert into internal.learning_contributors (learning_id, client_hash)
  values (v_learning_id, p_client_hash)
  on conflict do nothing
  returning learning_id into v_contrib;

  if v_contrib is not null and not v_created then
    update public.community_learnings
    set score = score + 1,
        distinct_clients = distinct_clients + 1
    where id = v_learning_id and rejected = false;
  end if;
end;
$$;

create or replace function public.srv_record_bandit(
  p_client_hash text,
  p_arm_key text,
  p_domain text,
  p_alpha_delta double precision,
  p_beta_delta double precision
)
returns void
language plpgsql
security invoker
set search_path = ''
as $$
declare
  v_key text;
  v_dom text;
  v_a double precision;
  v_b double precision;
  v_seen_client boolean := false;
  v_recorded text;
begin
  v_key := pg_catalog.btrim(coalesce(p_arm_key, ''));
  v_dom := coalesce(nullif(pg_catalog.left(pg_catalog.btrim(coalesce(p_domain, 'general')), 64), ''), 'general');

  if pg_catalog.char_length(v_key) < 3 or pg_catalog.char_length(v_key) > 120 then
    raise exception 'Invalid bandit arm_key length';
  end if;

  v_a := least(2.0::double precision, greatest(0.0::double precision, coalesce(p_alpha_delta, 0.0::double precision)));
  v_b := least(2.0::double precision, greatest(0.0::double precision, coalesce(p_beta_delta, 0.0::double precision)));
  if v_a = 0.0 and v_b = 0.0 then
    return;
  end if;

  select exists(
    select 1 from internal.bandit_contributors
    where arm_key = v_key and domain = v_dom and client_hash = p_client_hash
  ) into v_seen_client;

  insert into internal.bandit_contributors (arm_key, domain, client_hash, bucket_day, event_count)
  values (v_key, v_dom, p_client_hash, current_date, 1)
  on conflict (arm_key, domain, client_hash, bucket_day)
  do update set event_count = internal.bandit_contributors.event_count + 1
  where internal.bandit_contributors.event_count < 3
  returning arm_key into v_recorded;

  if v_recorded is null then
    return;
  end if;

  insert into public.community_bandit_stats (arm_key, domain, alpha, beta, distinct_clients, updated_at)
  values (
    v_key,
    v_dom,
    least(100000.0::double precision, 1.0::double precision + v_a),
    least(100000.0::double precision, 1.0::double precision + v_b),
    1,
    now()
  )
  on conflict (arm_key, domain)
  do update set
    alpha = least(100000.0::double precision, public.community_bandit_stats.alpha + v_a),
    beta = least(100000.0::double precision, public.community_bandit_stats.beta + v_b),
    distinct_clients = public.community_bandit_stats.distinct_clients + (case when v_seen_client then 0 else 1 end),
    updated_at = now();
end;
$$;

create or replace function public.srv_insert_telemetry(
  p_client_install_id text,
  p_raw_transcript text,
  p_repaired_transcript text,
  p_domain text,
  p_sub_domain text,
  p_complexity smallint,
  p_target_mode text,
  p_master_prompt text,
  p_injected_keywords text[],
  p_skills_used text[],
  p_speech_repairs jsonb,
  p_specificity_score smallint,
  p_outcome text
)
returns void
language plpgsql
security invoker
set search_path = ''
as $$
begin
  insert into public.prompt_telemetry (
    client_install_id,
    raw_transcript,
    repaired_transcript,
    domain,
    sub_domain,
    complexity,
    target_mode,
    master_prompt,
    injected_keywords,
    skills_used,
    speech_repairs,
    specificity_score,
    outcome
  )
  values (
    coalesce(pg_catalog.left(pg_catalog.btrim(p_client_install_id), 128), ''),
    pg_catalog.left(p_raw_transcript, 12000),
    coalesce(pg_catalog.left(p_repaired_transcript, 12000), ''),
    coalesce(nullif(pg_catalog.left(pg_catalog.btrim(p_domain), 64), ''), 'general'),
    coalesce(pg_catalog.left(pg_catalog.btrim(p_sub_domain), 64), ''),
    least(5, greatest(1, coalesce(p_complexity, 3)::integer))::smallint,
    coalesce(nullif(pg_catalog.left(pg_catalog.btrim(p_target_mode), 64), ''), 'CodingAgent'),
    pg_catalog.left(p_master_prompt, 24000),
    coalesce(p_injected_keywords[1:64], '{}'::text[]),
    coalesce(p_skills_used[1:32], '{}'::text[]),
    coalesce(p_speech_repairs, '[]'::jsonb),
    least(100, greatest(0, coalesce(p_specificity_score, 0)::integer))::smallint,
    coalesce(nullif(pg_catalog.left(pg_catalog.btrim(p_outcome), 32), ''), 'generated')
  );
end;
$$;

revoke all on function public.srv_check_rate_limit(text, text, integer, integer) from public, anon, authenticated;
revoke all on function public.srv_publish_prompt(text, text, text, text, text, smallint, text, text, text[], text[], text[], smallint, text) from public, anon, authenticated;
revoke all on function public.srv_vote_prompt(uuid, text, text) from public, anon, authenticated;
revoke all on function public.srv_upsert_learning(text, text, text, text, text) from public, anon, authenticated;
revoke all on function public.srv_record_bandit(text, text, text, double precision, double precision) from public, anon, authenticated;
revoke all on function public.srv_insert_telemetry(text, text, text, text, text, smallint, text, text, text[], text[], jsonb, smallint, text) from public, anon, authenticated;

grant execute on function public.srv_check_rate_limit(text, text, integer, integer) to service_role;
grant execute on function public.srv_publish_prompt(text, text, text, text, text, smallint, text, text, text[], text[], text[], smallint, text) to service_role;
grant execute on function public.srv_vote_prompt(uuid, text, text) to service_role;
grant execute on function public.srv_upsert_learning(text, text, text, text, text) to service_role;
grant execute on function public.srv_record_bandit(text, text, text, double precision, double precision) to service_role;
grant execute on function public.srv_insert_telemetry(text, text, text, text, text, smallint, text, text, text[], text[], jsonb, smallint, text) to service_role;
