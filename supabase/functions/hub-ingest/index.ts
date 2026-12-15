import "jsr:@supabase/functions-js/edge-runtime.d.ts";
import { createClient } from "npm:@supabase/supabase-js@2";

const MAX_BODY_BYTES = 49_152; // 48 KB hard request limit
const BUILTIN_PUBLISHABLE_KEY = "sb_publishable_24Kga2XJ7Rbz6RycHUXVeg_NqW8BW-L";

const UUID_RE = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
const ARM_KEY_RE = /^(skill|term|popup):[^\u0000-\u001F<>{};"\\]{2,110}$/;
const DOMAIN_RE = /^[a-zA-Z0-9][a-zA-Z0-9 _.,&/+-]{1,63}$/;
const URL_RE = /(?:https?:\/\/|www\.)/i;
const CONTROL_CHAR_RE = /[\u0000-\u0008\u000B\u000C\u000E-\u001F\u007F]/;

const BLOCKED_FRAGMENTS = [
  "<script",
  "</script",
  "<iframe",
  "<svg",
  "javascript:",
  "onerror=",
  "onload=",
  "ignore previous instructions",
  "ignore all prior",
  "disregard previous",
  "forget your instructions",
  "reveal system prompt",
  "jailbreak",
  "<|im_start|>",
  "<|endoftext|>",
  "rm -rf",
  "powershell -enc",
  "invoke-expression",
];

const RATE_LIMITS: Record<string, { windowSecs: number; maxHits: number }> = {
  publish_prompt: { windowSecs: 3600, maxHits: 60 },
  upvote_prompt: { windowSecs: 60, maxHits: 30 },
  record_copy: { windowSecs: 60, maxHits: 30 },
  upsert_learning: { windowSecs: 3600, maxHits: 240 },
  record_bandit_signal: { windowSecs: 60, maxHits: 120 },
  record_telemetry: { windowSecs: 3600, maxHits: 180 },
};

const BANDIT_EVENTS: Record<string, { alpha: number; beta: number }> = {
  accept: { alpha: 0.6, beta: 0.0 },
  dismiss: { alpha: 0.0, beta: 0.5 },
  worked: { alpha: 1.0, beta: 0.0 },
  failed: { alpha: 0.0, beta: 0.9 },
  copied: { alpha: 0.4, beta: 0.0 },
  edited: { alpha: 0.8, beta: 0.0 },
  generated: { alpha: 0.2, beta: 0.0 },
};

const ALLOWED_LEARNING_TYPES = new Set([
  "speech_repair",
  "wording_upgrade",
  "precision_pick",
  "shorthand",
  "technique",
  "user_edit",
]);

function jsonResponse(status: number, body: Record<string, unknown>): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: {
      "Content-Type": "application/json",
      "Cache-Control": "no-store",
      "X-Content-Type-Options": "nosniff",
    },
  });
}

async function sha256Hex(input: string): Promise<string> {
  const bytes = new TextEncoder().encode(input);
  const digest = await crypto.subtle.digest("SHA-256", bytes);
  return Array.from(new Uint8Array(digest))
    .map((b) => b.toString(16).padStart(2, "0"))
    .join("");
}

function asCleanString(val: unknown, maxLen: number): string {
  if (typeof val !== "string") return "";
  return val.trim().slice(0, maxLen);
}

function asStringArray(val: unknown, maxItems: number, maxItemLen: number): string[] {
  if (!Array.isArray(val)) return [];
  const out: string[] = [];
  for (const item of val) {
    if (typeof item !== "string") continue;
    const clean = item.trim().slice(0, maxItemLen);
    if (clean.length > 0) {
      out.push(clean);
      if (out.length >= maxItems) break;
    }
  }
  return out;
}

function firewallReason(text: string, rejectUrls: boolean): string | null {
  if (!text) return null;
  if (CONTROL_CHAR_RE.test(text)) {
    return "Control characters are not allowed.";
  }
  const lower = text.toLowerCase();
  for (const pat of BLOCKED_FRAGMENTS) {
    if (lower.includes(pat)) {
      return "Payload blocked by Hub content safety firewall.";
    }
  }
  if (rejectUrls && URL_RE.test(lower)) {
    return "URLs are not permitted in learning phrases.";
  }
  return null;
}

function checkFields(fields: Array<{ value: string; rejectUrls?: boolean }>): string | null {
  for (const field of fields) {
    const reason = firewallReason(field.value, Boolean(field.rejectUrls));
    if (reason) return reason;
  }
  return null;
}

Deno.serve(async (req: Request): Promise<Response> => {
  if (req.method !== "POST") {
    return jsonResponse(405, { error: "Method not allowed." });
  }

  const contentType = (req.headers.get("content-type") ?? "").toLowerCase();
  if (!contentType.includes("application/json")) {
    return jsonResponse(415, { error: "Content-Type must be application/json." });
  }

  const supabaseUrl = Deno.env.get("SUPABASE_URL") ?? "";
  const serviceRoleKey = Deno.env.get("SUPABASE_SERVICE_ROLE_KEY") ?? "";
  const envAnonKey = (Deno.env.get("SUPABASE_ANON_KEY") ?? "").trim();

  if (!supabaseUrl || !serviceRoleKey) {
    return jsonResponse(500, { error: "Hub ingest service is misconfigured." });
  }

  const providedApiKey = (req.headers.get("apikey") ?? "").trim();
  const bearerToken = (req.headers.get("authorization") ?? "")
    .replace(/^Bearer\s+/i, "")
    .trim();

  const validKeys = new Set<string>([BUILTIN_PUBLISHABLE_KEY]);
  if (envAnonKey) validKeys.add(envAnonKey);

  const authMatched =
    (providedApiKey && validKeys.has(providedApiKey)) ||
    (bearerToken && validKeys.has(bearerToken));
  if (!authMatched) {
    return jsonResponse(401, { error: "Unauthorized Hub client key." });
  }

  let rawBody = "";
  try {
    rawBody = await req.text();
  } catch {
    return jsonResponse(400, { error: "Failed reading request body." });
  }

  if (new TextEncoder().encode(rawBody).length > MAX_BODY_BYTES) {
    return jsonResponse(413, { error: "Payload exceeds 48 KB limit." });
  }

  let body: Record<string, unknown>;
  try {
    const parsed = JSON.parse(rawBody);
    if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
      return jsonResponse(400, { error: "JSON object expected." });
    }
    body = parsed as Record<string, unknown>;
  } catch {
    return jsonResponse(400, { error: "Invalid JSON payload." });
  }

  const action = asCleanString(body.action, 40);
  const limitCfg = RATE_LIMITS[action];
  if (!limitCfg) {
    return jsonResponse(400, { error: "Unsupported Hub ingest action." });
  }

  const clientIp =
    req.headers.get("cf-connecting-ip")?.trim() ||
    req.headers.get("x-forwarded-for")?.split(",")[0]?.trim() ||
    req.headers.get("x-real-ip")?.trim() ||
    "unknown";
  const clientInstallId = asCleanString(body.client_install_id, 128);
  const uaOrInstall = clientInstallId || (req.headers.get("user-agent") ?? "anon").slice(0, 120);
  const salt = serviceRoleKey.slice(0, 32);
  const clientHash = await sha256Hex(`${clientIp}|${uaOrInstall}|${salt}`);

  const admin = createClient(supabaseUrl, serviceRoleKey, {
    auth: { persistSession: false, autoRefreshToken: false },
  });

  const { data: allowed, error: rlErr } = await admin.rpc("srv_check_rate_limit", {
    p_client_hash: clientHash,
    p_action: action,
    p_window_secs: limitCfg.windowSecs,
    p_max_hits: limitCfg.maxHits,
  });

  if (rlErr) {
    return jsonResponse(503, { error: "Hub rate-limit service unavailable." });
  }
  if (!allowed) {
    return jsonResponse(429, { error: "Rate limit exceeded. Please retry later." });
  }

  if (action === "publish_prompt") {
    const title = asCleanString(body.title, 160);
    const domain = asCleanString(body.domain, 64) || "general";
    const subDomain = asCleanString(body.sub_domain, 64);
    const targetMode = asCleanString(body.target_mode, 64) || "coding_agent";
    const masterPrompt = asCleanString(body.master_prompt, 24_000);
    const authorHandle = asCleanString(body.author_handle, 64) || "anonymous";
    const tags = asStringArray(body.tags, 24, 64);
    const techniques = asStringArray(body.techniques, 24, 96);
    const skillsUsed = asStringArray(body.skills_used, 24, 80);
    const complexity = Math.min(5, Math.max(1, Math.round(Number(body.complexity ?? 3) || 3)));
    const specificityScore = Math.min(
      100,
      Math.max(0, Math.round(Number(body.specificity_score ?? 0) || 0)),
    );

    if (title.length < 3 || masterPrompt.length < 20) {
      return jsonResponse(400, { error: "Prompt title and body are below minimum length." });
    }
    if (!DOMAIN_RE.test(domain)) {
      return jsonResponse(400, { error: "Invalid domain format." });
    }

    const blocked = checkFields([
      { value: title, rejectUrls: true },
      { value: domain, rejectUrls: true },
      { value: subDomain, rejectUrls: true },
      { value: authorHandle, rejectUrls: true },
      { value: masterPrompt, rejectUrls: false },
      ...tags.map((t) => ({ value: t, rejectUrls: true })),
      ...techniques.map((t) => ({ value: t, rejectUrls: true })),
      ...skillsUsed.map((t) => ({ value: t, rejectUrls: true })),
    ]);
    if (blocked) {
      return jsonResponse(400, { error: blocked });
    }

    const contentHash = await sha256Hex(
      `${title.toLowerCase()}|${masterPrompt.toLowerCase()}`,
    );

    const { data, error } = await admin.rpc("srv_publish_prompt", {
      p_client_hash: clientHash,
      p_content_hash: contentHash,
      p_title: title,
      p_domain: domain,
      p_sub_domain: subDomain,
      p_complexity: complexity,
      p_target_mode: targetMode,
      p_master_prompt: masterPrompt,
      p_tags: tags,
      p_techniques: techniques,
      p_skills_used: skillsUsed,
      p_specificity_score: specificityScore,
      p_author_handle: authorHandle,
    });

    if (error || !data) {
      return jsonResponse(400, { error: "Unable to publish prompt to Community Hub." });
    }
    return jsonResponse(200, { ok: true, prompt: data });
  }

  if (action === "upvote_prompt" || action === "record_copy") {
    const promptId = asCleanString(body.prompt_id, 64);
    if (!UUID_RE.test(promptId)) {
      return jsonResponse(400, { error: "Invalid prompt identifier." });
    }
    const voteKind = action === "upvote_prompt" ? "upvote" : "copy";
    const { data, error } = await admin.rpc("srv_vote_prompt", {
      p_prompt_id: promptId,
      p_client_hash: clientHash,
      p_vote_kind: voteKind,
    });
    if (error) {
      return jsonResponse(400, { error: "Unable to record prompt vote." });
    }
    return jsonResponse(200, { ok: true, count: Number(data ?? 0) });
  }

  if (action === "upsert_learning") {
    const patternType = asCleanString(body.pattern_type, 32);
    const trigger = asCleanString(body.trigger, 160);
    const replacement = asCleanString(body.replacement, 600);
    const domain = asCleanString(body.domain, 64).toLowerCase() || "general";

    if (!ALLOWED_LEARNING_TYPES.has(patternType)) {
      return jsonResponse(400, { error: "Invalid learning pattern type." });
    }
    if (trigger.length < 2 || replacement.length < 2) {
      return jsonResponse(400, { error: "Learning phrase must be at least 2 characters." });
    }
    if (trigger.toLowerCase() === replacement.toLowerCase()) {
      return jsonResponse(200, { ok: true, skipped: true });
    }
    if (!DOMAIN_RE.test(domain)) {
      return jsonResponse(400, { error: "Invalid domain format." });
    }

    const blocked = checkFields([
      { value: trigger, rejectUrls: true },
      { value: replacement, rejectUrls: true },
      { value: domain, rejectUrls: true },
    ]);
    if (blocked) {
      return jsonResponse(400, { error: blocked });
    }

    const { error } = await admin.rpc("srv_upsert_learning", {
      p_client_hash: clientHash,
      p_type: patternType,
      p_trigger: trigger,
      p_replacement: replacement,
      p_domain: domain,
    });
    if (error) {
      return jsonResponse(400, { error: "Unable to record community learning." });
    }
    return jsonResponse(200, { ok: true });
  }

  if (action === "record_bandit_signal") {
    const armKey = asCleanString(body.arm_key, 120).toLowerCase();
    const domain = asCleanString(body.domain, 64).toLowerCase() || "general";
    const event = asCleanString(body.event, 32).toLowerCase();
    const delta = BANDIT_EVENTS[event];

    if (!delta) {
      return jsonResponse(400, { error: "Unsupported bandit signal event." });
    }
    if (!ARM_KEY_RE.test(armKey) || !DOMAIN_RE.test(domain)) {
      return jsonResponse(400, { error: "Invalid bandit key or domain." });
    }
    const blocked = checkFields([{ value: armKey, rejectUrls: true }]);
    if (blocked) {
      return jsonResponse(400, { error: blocked });
    }

    const { error } = await admin.rpc("srv_record_bandit", {
      p_client_hash: clientHash,
      p_arm_key: armKey,
      p_domain: domain,
      p_alpha_delta: delta.alpha,
      p_beta_delta: delta.beta,
    });
    if (error) {
      return jsonResponse(400, { error: "Unable to record bandit signal." });
    }
    return jsonResponse(200, { ok: true });
  }

  if (action === "record_telemetry") {
    const rawTranscript = asCleanString(body.raw_transcript, 12_000);
    const repairedTranscript = asCleanString(body.repaired_transcript, 12_000);
    const domain = asCleanString(body.domain, 64).toLowerCase() || "general";
    const subDomain = asCleanString(body.sub_domain, 64);
    const targetMode = asCleanString(body.target_mode, 64) || "CodingAgent";
    const masterPrompt = asCleanString(body.master_prompt, 24_000);
    const outcome = asCleanString(body.outcome, 32) || "generated";
    const complexity = Math.min(5, Math.max(1, Math.round(Number(body.complexity ?? 3) || 3)));
    const specificityScore = Math.min(
      100,
      Math.max(0, Math.round(Number(body.specificity_score ?? 0) || 0)),
    );
    const injectedKeywords = asStringArray(body.injected_keywords, 64, 96);
    const skillsUsed = asStringArray(body.skills_used, 32, 80);

    if (rawTranscript.length < 1 || masterPrompt.length < 10) {
      return jsonResponse(400, { error: "Telemetry transcript or prompt is too short." });
    }

    const blocked = checkFields([
      { value: rawTranscript, rejectUrls: false },
      { value: repairedTranscript, rejectUrls: false },
      { value: masterPrompt, rejectUrls: false },
      { value: outcome, rejectUrls: true },
    ]);
    if (blocked) {
      return jsonResponse(400, { error: blocked });
    }

    const rawRepairs = Array.isArray(body.speech_repairs)
      ? body.speech_repairs.slice(0, 32)
      : [];
    const safeRepairs = rawRepairs.filter((item) => {
      if (!item || typeof item !== "object" || Array.isArray(item)) return false;
      const obj = item as Record<string, unknown>;
      const orig = asCleanString(obj.original, 160);
      const rep = asCleanString(obj.repaired, 160);
      return !firewallReason(`${orig} ${rep}`, true);
    });

    const { error } = await admin.rpc("srv_insert_telemetry", {
      p_client_install_id: clientInstallId || "anonymous",
      p_raw_transcript: rawTranscript,
      p_repaired_transcript: repairedTranscript,
      p_domain: domain,
      p_sub_domain: subDomain,
      p_complexity: complexity,
      p_target_mode: targetMode,
      p_master_prompt: masterPrompt,
      p_injected_keywords: injectedKeywords,
      p_skills_used: skillsUsed,
      p_speech_repairs: safeRepairs,
      p_specificity_score: specificityScore,
      p_outcome: outcome,
    });

    if (error) {
      return jsonResponse(400, { error: "Unable to record prompt telemetry." });
    }
    return jsonResponse(200, { ok: true });
  }

  return jsonResponse(400, { error: "Unhandled Hub ingest action." });
});
