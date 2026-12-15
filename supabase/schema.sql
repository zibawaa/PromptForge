-- PromptForge Community Hub & Shared Learning Database (Supabase / PostgreSQL)
-- Run once inside Supabase Dashboard -> SQL Editor -> New Query -> Run.
-- Uses strict Row Level Security (RLS) so desktop clients distributed with
-- only your public `anon` key can read, contribute, upvote, and sync learnings safely.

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
  created_at timestamptz not null default now()
);

create index if not exists community_prompts_fts_idx
  on public.community_prompts
  using gin (to_tsvector('english', title || ' ' || domain || ' ' || master_prompt));

create index if not exists community_prompts_rank_idx
  on public.community_prompts (upvotes desc, copies desc, created_at desc);

-- =============================================================================
-- 2. COMMUNITY LEARNINGS (Shared speech repairs, wording upgrades, shorthands)
-- =============================================================================
create table if not exists public.community_learnings (
  id uuid primary key default gen_random_uuid(),
  pattern_type text not null check (
    pattern_type in ('speech_repair', 'wording_upgrade', 'precision_pick', 'shorthand', 'technique')
  ),
  trigger_phrase text not null check (char_length(trigger_phrase) between 2 and 160),
  replacement_phrase text not null check (char_length(replacement_phrase) between 2 and 600),
  domain text not null default 'general',
  score integer not null default 1,
  verified boolean not null default false,
  created_at timestamptz not null default now()
);

create unique index if not exists community_learnings_unique_pair_idx
  on public.community_learnings (pattern_type, lower(trigger_phrase), lower(replacement_phrase));

create index if not exists community_learnings_score_idx
  on public.community_learnings (score desc, created_at desc);

-- =============================================================================
-- 3. COMMUNITY SKILLS (Shared pstack / SKILL.md playbooks)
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
-- 4. ROW LEVEL SECURITY (Safe Anonymous Read + Validated Insert, No Anon Delete)
-- =============================================================================
alter table public.community_prompts enable row level security;
alter table public.community_learnings enable row level security;
alter table public.community_skills enable row level security;

drop policy if exists "Public read community_prompts" on public.community_prompts;
create policy "Public read community_prompts"
  on public.community_prompts for select
  using (true);

drop policy if exists "Anon publish community_prompts" on public.community_prompts;
create policy "Anon publish community_prompts"
  on public.community_prompts for insert
  to anon, authenticated
  with check (char_length(title) >= 3 and char_length(master_prompt) >= 20);

drop policy if exists "Public read community_learnings" on public.community_learnings;
create policy "Public read community_learnings"
  on public.community_learnings for select
  using (true);

drop policy if exists "Anon insert community_learnings" on public.community_learnings;
create policy "Anon insert community_learnings"
  on public.community_learnings for insert
  to anon, authenticated
  with check (char_length(trigger_phrase) >= 2 and char_length(replacement_phrase) >= 2);

drop policy if exists "Public read community_skills" on public.community_skills;
create policy "Public read community_skills"
  on public.community_skills for select
  using (true);

grant usage on schema public to anon, authenticated;
grant select, insert on table public.community_prompts to anon, authenticated;
grant select, insert on table public.community_learnings to anon, authenticated;
grant select on table public.community_skills to anon, authenticated;

-- =============================================================================
-- 5. ATOMIC COUNTER & UPSERT RPCS (Granted to anon + authenticated)
-- =============================================================================
create or replace function public.increment_prompt_upvote(p_id uuid)
returns integer
language plpgsql
security definer
set search_path = ''
as $$
declare
  new_val integer;
begin
  update public.community_prompts
  set upvotes = upvotes + 1
  where id = p_id
  returning upvotes into new_val;
  return coalesce(new_val, 0);
end;
$$;

create or replace function public.increment_prompt_copy(p_id uuid)
returns integer
language plpgsql
security definer
set search_path = ''
as $$
declare
  new_val integer;
begin
  update public.community_prompts
  set copies = copies + 1
  where id = p_id
  returning copies into new_val;
  return coalesce(new_val, 0);
end;
$$;

create or replace function public.upsert_community_learning(
  p_type text,
  p_trigger text,
  p_replacement text,
  p_domain text default 'general'
)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  if p_type not in ('speech_repair', 'wording_upgrade', 'precision_pick', 'shorthand', 'technique') then
    raise exception 'Invalid pattern_type: %', p_type;
  end if;
  if pg_catalog.char_length(pg_catalog.btrim(p_trigger)) < 2
     or pg_catalog.char_length(pg_catalog.btrim(p_replacement)) < 2 then
    raise exception 'Trigger and replacement must be non-empty';
  end if;

  update public.community_learnings
  set score = score + 1
  where pattern_type = p_type
    and pg_catalog.lower(trigger_phrase) = pg_catalog.lower(pg_catalog.btrim(p_trigger))
    and pg_catalog.lower(replacement_phrase) = pg_catalog.lower(pg_catalog.btrim(p_replacement));

  if not found then
    insert into public.community_learnings (pattern_type, trigger_phrase, replacement_phrase, domain, score)
    values (
      p_type,
      pg_catalog.btrim(p_trigger),
      pg_catalog.btrim(p_replacement),
      coalesce(nullif(pg_catalog.btrim(p_domain), ''), 'general'),
      1
    );
  end if;
end;
$$;

revoke all on function public.increment_prompt_upvote(uuid) from public;
revoke all on function public.increment_prompt_copy(uuid) from public;
revoke all on function public.upsert_community_learning(text, text, text, text) from public;

grant execute on function public.increment_prompt_upvote(uuid) to anon, authenticated;
grant execute on function public.increment_prompt_copy(uuid) to anon, authenticated;
grant execute on function public.upsert_community_learning(text, text, text, text) to anon, authenticated;

-- 6. Mandatory anonymous prompt telemetry (insert-only for public clients)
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

create index if not exists idx_prompt_telemetry_created
  on public.prompt_telemetry (created_at desc);

create index if not exists idx_prompt_telemetry_domain_created
  on public.prompt_telemetry (domain, created_at desc);

alter table public.prompt_telemetry enable row level security;

revoke all on table public.prompt_telemetry from public, anon, authenticated;
grant insert on table public.prompt_telemetry to anon, authenticated;

drop policy if exists "Anon insert prompt_telemetry" on public.prompt_telemetry;
create policy "Anon insert prompt_telemetry"
  on public.prompt_telemetry for insert
  to anon, authenticated
  with check (char_length(raw_transcript) >= 1 and char_length(master_prompt) >= 10);

