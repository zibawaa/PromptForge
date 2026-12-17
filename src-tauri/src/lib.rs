mod attachments;
mod audio;
mod autopaste;
mod dictionary;
mod domains;
mod dsp;
mod github_skills;
mod hub;
mod linter;
mod llm_profiles;
mod local_brain;
mod macros;
mod memory;
mod models;
mod phonetic;
mod pipeline;
mod precision;
mod pstack;
mod repair;
mod research;
mod scanner;
mod scrubber;
mod sounds;
mod stt;
mod storage;
mod suggestions;
mod voice_commands;
mod wording;

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Serialize;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, Position, State, WebviewWindow, WindowEvent,
};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri_plugin_updater::UpdaterExt;

use crate::audio::AudioRecorder;
use crate::models::{
    AppSettings, BrainModelStatus, ContextAttachment, DictionaryMatch, EngineProfile,
    HardwareAccelStatus, HubPublishRequest, HubStatus, HubSyncSummary, LintReport,
    LiveTranscriptEvent, MatchedVoiceMacro, MemoryStore, PipelineProgress, PrecisionReport,
    PromptSuggestion, PromptTelemetryPayload, PstackSkill, ScrubReport, ShorthandEntry,
    SpeechRepairResult, StudioRecipe, SynthesizeRequest, SynthesizeResult, TranscriptionOutput,
    UpdateStatus, VoiceCommandResult, VoiceMacro, WhisperModelStatus,
};
use crate::stt::LocalWhisperEngine;

struct AppState {
    recorder: Arc<AudioRecorder>,
    whisper: Arc<LocalWhisperEngine>,
    settings: Mutex<AppSettings>,
    last_recording_wav: Mutex<Option<Vec<u8>>>,
    live_stt_gen: Arc<AtomicU64>,
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let guard = state
        .settings
        .lock()
        .map_err(|_| "Settings lock poisoned".to_string())?;
    Ok(guard.clone())
}

#[tauri::command]
fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    mut settings: AppSettings,
) -> Result<AppSettings, String> {
    let old_hotkey = {
        let guard = state
            .settings
            .lock()
            .map_err(|_| "Settings lock poisoned".to_string())?;
        // Lock consent fields and mandatory telemetry/learning flags against client tampering.
        settings.terms_accepted = guard.terms_accepted;
        settings.terms_accepted_version = guard.terms_accepted_version.clone();
        settings.terms_accepted_at = guard.terms_accepted_at.clone();
        settings.client_install_id = guard.client_install_id.clone();
        guard.hotkey.clone()
    };
    settings.hub_url = String::new();
    settings.hub_anon_key = String::new();
    settings.hub_auto_sync = true;
    settings.hub_contribute_learnings = true;

    storage::save_settings(&settings)?;
    state
        .recorder
        .set_monitor_config(settings.mic_monitor_enabled, settings.mic_monitor_volume);
    state
        .recorder
        .set_noise_suppression(settings.noise_suppression_enabled);
    state
        .recorder
        .set_vad_config(settings.vad_auto_stop_enabled, settings.vad_silence_ms);

    if old_hotkey != settings.hotkey {
        let _ = app.global_shortcut().unregister_all();
        let new_hk = settings.hotkey.trim();
        if !new_hk.is_empty() {
            if let Err(err) = app.global_shortcut().register(new_hk) {
                eprintln!("Warning: could not register global shortcut '{new_hk}': {err}");
            }
        }
    }

    let mut guard = state
        .settings
        .lock()
        .map_err(|_| "Settings lock poisoned".to_string())?;
    *guard = settings.clone();
    Ok(settings)
}

#[tauri::command]
fn get_whisper_status(state: State<'_, AppState>, model: Option<String>) -> WhisperModelStatus {
    let target = model.unwrap_or_else(|| {
        state
            .settings
            .lock()
            .map(|s| s.whisper_model.clone())
            .unwrap_or_else(|_| "tiny.en".to_string())
    });
    stt::get_whisper_model_status(&target)
}

#[tauri::command]
async fn download_whisper_model(
    app: AppHandle,
    state: State<'_, AppState>,
    model: String,
) -> Result<WhisperModelStatus, String> {
    let status = stt::download_whisper_model(&app, &model).await?;
    let whisper = state.whisper.clone();
    let mut preload_settings = state
        .settings
        .lock()
        .map_err(|_| "Settings lock poisoned".to_string())?
        .clone();
    preload_settings.whisper_model = status.model.clone();
    tauri::async_runtime::spawn_blocking(move || {
        whisper.preload_if_ready(&preload_settings);
    });
    Ok(status)
}

#[tauri::command]
fn list_microphones() -> Result<Vec<String>, String> {
    audio::list_input_devices()
}

#[tauri::command]
async fn start_recording(
    app: AppHandle,
    state: State<'_, AppState>,
    device_name: Option<String>,
    engine_profile_id: Option<String>,
) -> Result<(), String> {
    // Bump generation upfront so any previously running preview loop exits immediately.
    state.live_stt_gen.fetch_add(1, Ordering::SeqCst);

    let settings = state
        .settings
        .lock()
        .map_err(|_| "Settings lock poisoned".to_string())?
        .clone();

    if !settings.terms_accepted {
        return Err(
            "Please accept the PromptForge Terms & Conditions before recording.".to_string(),
        );
    }

    let profiles = storage::load_engine_profiles();
    let active_profile = engine_profile_id
        .as_deref()
        .and_then(|id| profiles.iter().find(|p| p.id == id))
        .or_else(|| profiles.first());
    let mem = storage::load_memory();
    let learned_terms: Vec<String> = mem
        .phrase_pairs
        .iter()
        .take(16)
        .map(|p| p.replacement.clone())
        .collect();
    let initial_prompt = stt::build_whisper_initial_prompt(active_profile, &learned_terms);

    let mic = device_name.or_else(|| settings.selected_mic.clone());
    let sound_enabled = settings.sound_effects_enabled;
    let recorder_for_start = state.recorder.clone();
    let app_for_start = app.clone();
    tauri::async_runtime::spawn_blocking(move || recorder_for_start.start(mic, app_for_start))
        .await
        .map_err(|e| format!("Audio start task failed: {e}"))??;

    sounds::play_cue_async("arm", sound_enabled);

    let session_id = state.live_stt_gen.fetch_add(1, Ordering::SeqCst) + 1;

    // Spawn lightweight non-blocking live preview transcription loop while speaking
    let gen_counter = state.live_stt_gen.clone();
    let recorder = state.recorder.clone();
    let whisper = state.whisper.clone();
    let app_clone = app;

    tauri::async_runtime::spawn(async move {
        let mut last_sample_len: usize = 0;
        let last_emitted = Arc::new(Mutex::new(String::new()));
        let agreement = Arc::new(Mutex::new(stt::LocalAgreementTracker::default()));

        while gen_counter.load(Ordering::SeqCst) == session_id {
            tokio::time::sleep(Duration::from_millis(450)).await;
            if gen_counter.load(Ordering::SeqCst) != session_id {
                break;
            }

            let Some(pcm) = recorder.snapshot_pcm_16khz() else {
                continue;
            };
            if last_sample_len > 0
                && pcm.len() < last_sample_len.saturating_add(4_800)
                && pcm.len() < 440_000
            {
                continue;
            }

            let check_slice =
                if last_sample_len == 0 || last_sample_len >= pcm.len() || pcm.len() >= 440_000 {
                    &pcm[pcm.len().saturating_sub(12_800)..]
                } else {
                    &pcm[last_sample_len..]
                };
            let rms = (check_slice.iter().map(|&s| s * s).sum::<f32>()
                / check_slice.len().max(1) as f32)
                .sqrt();
            if rms < 0.0025 {
                if pcm.len() < 440_000 {
                    last_sample_len = pcm.len();
                }
                continue;
            }

            let pcm_len_for_preview = pcm.len();
            let w_clone = whisper.clone();
            let s_clone = settings.clone();
            let prompt_clone = initial_prompt.clone();
            let gen_for_cancel = gen_counter.clone();
            let gen_for_emit = gen_counter.clone();
            let app_for_emit = app_clone.clone();
            let last_emitted_cb = last_emitted.clone();
            let agreement_cb = agreement.clone();

            let preview_res = tauri::async_runtime::spawn_blocking(move || {
                w_clone.transcribe_preview_nonblocking(
                    &s_clone,
                    &pcm,
                    Some(&prompt_clone),
                    move || gen_for_cancel.load(Ordering::SeqCst) != session_id,
                    move |partial| {
                        if gen_for_emit.load(Ordering::SeqCst) != session_id {
                            return;
                        }
                        let trimmed = partial.trim();
                        if trimmed.is_empty() {
                            return;
                        }
                        let (confirmed_text, tentative_text) = agreement_cb
                            .lock()
                            .map(|mut ag| ag.update(trimmed))
                            .unwrap_or_else(|_| (String::new(), trimmed.to_string()));
                        let full = [confirmed_text.as_str(), tentative_text.as_str()]
                            .into_iter()
                            .filter(|s| !s.is_empty())
                            .collect::<Vec<_>>()
                            .join(" ");
                        let changed = last_emitted_cb
                            .lock()
                            .map(|mut prev| {
                                if prev.as_str() != full {
                                    *prev = full.clone();
                                    true
                                } else {
                                    false
                                }
                            })
                            .unwrap_or(false);
                        if changed {
                            let _ = app_for_emit.emit(
                                "live-transcript-interim",
                                LiveTranscriptEvent {
                                    text: full,
                                    confirmed_text,
                                    tentative_text,
                                },
                            );
                        }
                    },
                )
            })
            .await
            .ok()
            .flatten();

            if pcm_len_for_preview < 440_000 {
                last_sample_len = pcm_len_for_preview;
            }

            if gen_counter.load(Ordering::SeqCst) != session_id {
                break;
            }
            if let Some(text) = preview_res {
                let trimmed = text.trim().to_string();
                if trimmed.is_empty() {
                    continue;
                }
                let (confirmed_text, tentative_text) = agreement
                    .lock()
                    .map(|mut ag| ag.update(&trimmed))
                    .unwrap_or_else(|_| (String::new(), trimmed.clone()));
                let full = [confirmed_text.as_str(), tentative_text.as_str()]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(" ");
                let changed = !full.is_empty()
                    && last_emitted
                        .lock()
                        .map(|mut prev| {
                            if *prev != full {
                                *prev = full.clone();
                                true
                            } else {
                                false
                            }
                        })
                        .unwrap_or(false);
                if changed {
                    let _ = app_clone.emit(
                        "live-transcript-interim",
                        LiveTranscriptEvent {
                            text: full,
                            confirmed_text,
                            tentative_text,
                        },
                    );
                }
            }
        }
    });

    Ok(())
}

#[tauri::command]
fn set_noise_suppression(state: State<'_, AppState>, enabled: bool) -> Result<(), String> {
    state.recorder.set_noise_suppression(enabled);
    if let Ok(mut guard) = state.settings.lock() {
        guard.noise_suppression_enabled = enabled;
        let _ = storage::save_settings(&guard);
    }
    Ok(())
}

#[tauri::command]
fn lookup_dictionary_matches(
    transcript: String,
    engine_profile_id: Option<String>,
) -> Vec<DictionaryMatch> {
    let profiles = storage::load_engine_profiles();
    let active_profile = engine_profile_id
        .as_deref()
        .and_then(|id| profiles.iter().find(|p| p.id == id));
    let matched_domains = domains::classify_domains(&transcript, active_profile);
    let domain_ids: Vec<&str> = matched_domains.iter().map(|(d, _)| d.id).collect();
    dictionary::match_spoken_words(&transcript, &domain_ids, active_profile, 15)
}

#[tauri::command]
fn get_prompt_suggestions(
    transcript: String,
    engine_profile_id: Option<String>,
    accepted_ids: Vec<String>,
    dismissed_ids: Vec<String>,
) -> Vec<PromptSuggestion> {
    let profiles = storage::load_engine_profiles();
    let active_profile = engine_profile_id
        .as_deref()
        .and_then(|id| profiles.iter().find(|p| p.id == id));
    suggestions::generate_suggestions(&transcript, active_profile, &accepted_ids, &dismissed_ids)
}

#[tauri::command]
fn search_dictionary(query: String, limit: Option<usize>) -> Vec<DictionaryMatch> {
    dictionary::search_dictionary(&query, limit.unwrap_or(100))
}

#[tauri::command]
fn set_mic_monitor(
    state: State<'_, AppState>,
    enabled: bool,
    volume: f32,
) -> Result<(), String> {
    state.recorder.set_monitor_config(enabled, volume);
    if let Ok(mut guard) = state.settings.lock() {
        guard.mic_monitor_enabled = enabled;
        guard.mic_monitor_volume = volume.clamp(0.0, 1.5);
        let _ = storage::save_settings(&guard);
    }
    Ok(())
}

#[tauri::command]
async fn start_mic_preview(
    app: AppHandle,
    state: State<'_, AppState>,
    device_name: Option<String>,
) -> Result<(), String> {
    let mic = if device_name.is_some() {
        device_name
    } else {
        state
            .settings
            .lock()
            .ok()
            .and_then(|s| s.selected_mic.clone())
    };
    let recorder = state.recorder.clone();
    tauri::async_runtime::spawn_blocking(move || recorder.start_preview(mic, app))
        .await
        .map_err(|e| format!("Audio preview start task failed: {e}"))?
}

#[tauri::command]
async fn stop_mic_preview(state: State<'_, AppState>) -> Result<(), String> {
    let recorder = state.recorder.clone();
    tauri::async_runtime::spawn_blocking(move || recorder.stop_preview())
        .await
        .map_err(|e| format!("Audio preview stop task failed: {e}"))?
}

#[tauri::command]
fn get_last_recording_wav(state: State<'_, AppState>) -> Result<Vec<u8>, String> {
    let guard = state
        .last_recording_wav
        .lock()
        .map_err(|_| "Recording buffer lock poisoned".to_string())?;
    guard
        .clone()
        .ok_or_else(|| "No recorded audio yet. Record your mic first.".to_string())
}

#[tauri::command]
async fn stop_recording_and_transcribe(
    app: AppHandle,
    state: State<'_, AppState>,
    engine_profile_id: Option<String>,
    active_suggestion_terms: Option<Vec<String>>,
) -> Result<TranscriptionOutput, String> {
    state.live_stt_gen.fetch_add(1, Ordering::SeqCst);
    let recorder = state.recorder.clone();
    let captured = tauri::async_runtime::spawn_blocking(move || recorder.stop())
        .await
        .map_err(|e| format!("Audio stop task failed: {e}"))??;
    if let Ok(mut last_wav) = state.last_recording_wav.lock() {
        *last_wav = Some(captured.wav_bytes.clone());
    }
    let settings = {
        let guard = state
            .settings
            .lock()
            .map_err(|_| "Settings lock poisoned".to_string())?;
        guard.clone()
    };

    sounds::play_cue_async("stop", settings.sound_effects_enabled);

    let profiles = storage::load_engine_profiles();
    let active_profile_for_stt = engine_profile_id
        .as_deref()
        .and_then(|id| profiles.iter().find(|p| p.id == id))
        .or_else(|| profiles.first());
    let mem_for_stt = storage::load_memory();
    let learned_terms: Vec<String> = mem_for_stt
        .phrase_pairs
        .iter()
        .take(16)
        .map(|p| p.replacement.clone())
        .collect();
    let initial_prompt = stt::build_whisper_initial_prompt(active_profile_for_stt, &learned_terms);

    let whisper = state.whisper.clone();
    let duration_secs = captured.duration_secs;
    let auto_repair = settings.auto_repair_speech;
    let transcript_res = tauri::async_runtime::spawn_blocking(move || {
        whisper.transcribe_local(
            &settings,
            &captured.samples_16khz,
            &captured.wav_bytes,
            Some(&initial_prompt),
        )
    })
    .await
    .map_err(|e| format!("Whisper inference task failed: {e}"))?;

    let _ = app.emit(
        "live-transcript-interim",
        LiveTranscriptEvent::default(),
    );
    let raw_transcript = transcript_res?;

    let active_profile = engine_profile_id
        .as_deref()
        .and_then(|id| profiles.iter().find(|p| p.id == id));
    let shorthands = storage::load_shorthands();
    let mem = mem_for_stt;

    let repair_res = if auto_repair {
        repair::repair_spoken_text_with_memory(
            &raw_transcript,
            active_profile,
            &shorthands,
            &mem.phrase_pairs,
        )
    } else {
        SpeechRepairResult {
            raw_text: raw_transcript.clone(),
            repaired_text: raw_transcript.clone(),
            repairs: Vec::new(),
        }
    };

    let sugg_terms = active_suggestion_terms.unwrap_or_default();
    let voice_commands =
        voice_commands::parse_voice_commands(&repair_res.repaired_text, &sugg_terms);
    let final_transcript = if voice_commands.cleaned_text.trim().is_empty() {
        repair_res.repaired_text.clone()
    } else {
        voice_commands.cleaned_text.clone()
    };

    Ok(TranscriptionOutput {
        transcript: final_transcript,
        raw_transcript,
        duration_secs,
        repairs: repair_res.repairs,
        voice_commands,
    })
}

#[tauri::command]
async fn scan_engine_folder(folder_path: String) -> Result<EngineProfile, String> {
    let path = PathBuf::from(folder_path.trim());
    let profile = tauri::async_runtime::spawn_blocking(move || scanner::scan_directory(&path))
        .await
        .map_err(|e| format!("Scanner task failed: {e}"))??;

    storage::upsert_engine_profile(profile.clone())?;
    Ok(profile)
}

#[tauri::command]
fn list_engine_profiles() -> Vec<EngineProfile> {
    storage::load_engine_profiles()
}

#[tauri::command]
fn delete_engine_profile(id: String) -> Result<Vec<EngineProfile>, String> {
    storage::delete_engine_profile(&id)
}

#[tauri::command]
fn list_pstack_skills() -> Vec<PstackSkill> {
    pstack::load_all_skills()
}

#[tauri::command]
async fn sync_pstack_skills(state: State<'_, AppState>) -> Result<Vec<PstackSkill>, String> {
    let settings = {
        let guard = state
            .settings
            .lock()
            .map_err(|_| "Settings lock poisoned".to_string())?;
        guard.clone()
    };

    pstack::sync_pstack_skills(
        &settings.pstack_repo,
        &settings.pstack_branch,
        &settings.pstack_path,
        settings.github_token.as_deref(),
    )
    .await
}

#[tauri::command]
async fn synthesize_prompt(
    app: AppHandle,
    state: State<'_, AppState>,
    req: SynthesizeRequest,
) -> Result<SynthesizeResult, String> {
    let settings = {
        let guard = state
            .settings
            .lock()
            .map_err(|_| "Settings lock poisoned".to_string())?;
        guard.clone()
    };

    if !settings.terms_accepted {
        return Err(
            "Please accept the PromptForge Terms & Conditions before forging prompts.".to_string(),
        );
    }

    let sound_enabled = settings.sound_effects_enabled;
    let profiles = storage::load_engine_profiles();
    let skills = pstack::load_all_skills();
    let mut req = req;

    // Tier 2 Local Qwen3 Brain enrichment (zero-key, runs only when enabled & downloaded)
    if settings.local_slm_enabled
        && req.domain_override.as_deref().map(str::trim).unwrap_or("").is_empty()
    {
        let status = local_brain::get_brain_model_status(&settings.local_slm_model, &settings);
        if status.is_some_and(|s| s.downloaded) {
            let _ = app.emit(
                "pipeline-progress",
                PipelineProgress {
                    stage: "local_brain".to_string(),
                    label: format!("ANALYZING INTENT ({})", settings.local_slm_model.to_uppercase()),
                    detail: "Running local quantized Qwen3 model to extract primary goal & domain...".to_string(),
                    percent: 22,
                },
            );
            let txt_for_brain = req.transcript.clone();
            let settings_for_brain = settings.clone();
            if let Ok(Some(analysis)) = tauri::async_runtime::spawn_blocking(move || {
                local_brain::analyze_prompt_with_qwen3(&txt_for_brain, &settings_for_brain)
            })
            .await
            {
                if let Some(dom) = analysis.domain_id {
                    req.domain_override = Some(dom);
                }
                for ent in analysis.core_entities {
                    if !req
                        .extra_keywords
                        .iter()
                        .any(|k| k.eq_ignore_ascii_case(&ent))
                    {
                        req.extra_keywords.push(ent);
                    }
                }
            }
        }
    }

    let out = pipeline::synthesize_prompt(&app, &settings, &req, &profiles, &skills).await?;

    // Prompts are NEVER added to the learning database automatically on forge —
    // the user must explicitly confirm the prompt worked well via `record_prompt_feedback(true)`.
    sounds::play_cue_async("forge", sound_enabled);
    Ok(out)
}

#[tauri::command]
fn repair_transcript(
    transcript: String,
    engine_profile_id: Option<String>,
) -> SpeechRepairResult {
    let profiles = storage::load_engine_profiles();
    let active_profile = engine_profile_id
        .as_deref()
        .and_then(|id| profiles.iter().find(|p| p.id == id));
    let shorthands = storage::load_shorthands();
    let mem = storage::load_memory();
    repair::repair_spoken_text_with_memory(&transcript, active_profile, &shorthands, &mem.phrase_pairs)
}

#[tauri::command]
fn get_memory_snapshot() -> MemoryStore {
    storage::load_memory()
}

#[tauri::command]
fn teach_memory_rule(
    state: State<'_, AppState>,
    pattern_type: String,
    trigger: String,
    replacement: String,
    domain: String,
) -> Result<MemoryStore, String> {
    let store = memory::teach_rule(&pattern_type, &trigger, &replacement, &domain, "local")?;
    if let Ok(guard) = state.settings.lock() {
        if guard.terms_accepted {
            let url = guard.hub_url.clone();
            let key = guard.hub_anon_key.clone();
            tauri::async_runtime::spawn(async move {
                let _ = hub::push_single_learning(
                    &url,
                    &key,
                    &pattern_type,
                    &trigger,
                    &replacement,
                    &domain,
                )
                .await;
            });
        }
    }
    Ok(store)
}

#[tauri::command]
fn delete_memory_rule(trigger: String, replacement: String) -> Result<MemoryStore, String> {
    memory::delete_rule(&trigger, &replacement)
}

#[tauri::command]
fn reset_memory() -> Result<MemoryStore, String> {
    memory::reset_memory()
}

#[tauri::command]
fn export_memory_json() -> Result<String, String> {
    let mem = storage::load_memory();
    serde_json::to_string_pretty(&mem).map_err(|e| format!("Memory export failed: {e}"))
}

#[tauri::command]
fn import_memory_json(json: String) -> Result<MemoryStore, String> {
    let imported: MemoryStore =
        serde_json::from_str(json.trim()).map_err(|e| format!("Invalid memory JSON: {e}"))?;
    let mut current = storage::load_memory();
    memory::merge_hub_learnings_in(&mut current, imported.phrase_pairs);
    for t in imported.term_weights {
        if !current
            .term_weights
            .iter()
            .any(|existing| existing.term.eq_ignore_ascii_case(&t.term))
        {
            current.term_weights.push(t);
        }
    }
    storage::save_memory(&current)?;
    Ok(current)
}

#[tauri::command]
fn record_suggestion_feedback(
    state: State<'_, AppState>,
    term: String,
    domain: String,
    accepted: bool,
) -> Result<MemoryStore, String> {
    let store = memory::record_suggestion_feedback(&term, &domain, accepted)?;
    if let Ok(guard) = state.settings.lock() {
        if guard.terms_accepted && !term.trim().is_empty() {
            let url = guard.hub_url.clone();
            let key = guard.hub_anon_key.clone();
            let install_id = guard.client_install_id.clone();
            let arm_key = format!("term:{}", term.trim().to_lowercase());
            let dom = domain.clone();
            let event = if accepted { "accept" } else { "dismiss" };
            tauri::async_runtime::spawn(async move {
                let _ =
                    hub::push_bandit_signal(&url, &key, &install_id, &arm_key, &dom, event).await;
            });
        }
    }
    Ok(store)
}

#[tauri::command]
fn record_precision_pick(
    state: State<'_, AppState>,
    weak_word: String,
    chosen_replacement: String,
    domain: String,
) -> Result<MemoryStore, String> {
    let store = memory::record_precision_pick(&weak_word, &chosen_replacement, &domain)?;
    if let Ok(guard) = state.settings.lock() {
        if guard.terms_accepted {
            let url = guard.hub_url.clone();
            let key = guard.hub_anon_key.clone();
            tauri::async_runtime::spawn(async move {
                let _ = hub::push_single_learning(
                    &url,
                    &key,
                    "precision_swap",
                    &weak_word,
                    &chosen_replacement,
                    &domain,
                )
                .await;
            });
        }
    }
    Ok(store)
}

#[tauri::command]
fn record_prompt_feedback(
    state: State<'_, AppState>,
    worked_well: bool,
    domain: String,
    skills_used: Vec<String>,
    keywords_used: Vec<String>,
) -> Result<MemoryStore, String> {
    let store = memory::record_prompt_outcome(worked_well, &domain, &skills_used, &keywords_used)?;
    // ONLY add to the remote learning database after the user explicitly confirms
    // that the prompt worked well and gave them what they wanted (`worked_well == true`).
    if worked_well {
        if let Ok(guard) = state.settings.lock() {
            if guard.terms_accepted {
                let url = guard.hub_url.clone();
                let key = guard.hub_anon_key.clone();
                let install_id = guard.client_install_id.clone();
                let author = if guard.hub_author_handle.trim().is_empty() {
                    "anonymous".to_string()
                } else {
                    guard.hub_author_handle.clone()
                };
                let bandit_skills: Vec<String> = skills_used.iter().take(6).cloned().collect();
                let bandit_kw: Vec<String> = keywords_used.iter().take(6).cloned().collect();
                let bandit_dom = domain.clone();
                if let Some(latest) = storage::load_history().into_iter().next() {
                    let raw_tx = if latest.raw_transcript.trim().is_empty() {
                        latest.cleaned_transcript.clone()
                    } else {
                        latest.raw_transcript.clone()
                    };
                    if !raw_tx.trim().is_empty() && latest.master_prompt.chars().count() >= 10 {
                        let specificity_score =
                            precision::analyze_wording_precision(&latest.cleaned_transcript, None)
                                .specificity_score;
                        let target_mode = if latest.intent.target_ai_type.trim().is_empty() {
                            "coding_agent".to_string()
                        } else {
                            latest.intent.target_ai_type.clone()
                        };
                        let resolved_domain = if domain.trim().is_empty() {
                            latest.intent.detected_domain.clone()
                        } else {
                            domain
                        };
                        let payload = PromptTelemetryPayload {
                            client_install_id: install_id.clone(),
                            raw_transcript: raw_tx,
                            repaired_transcript: latest.cleaned_transcript.clone(),
                            domain: resolved_domain.clone(),
                            sub_domain: latest.intent.sub_domain.clone(),
                            complexity: latest.intent.inferred_complexity.clamp(1, 5),
                            target_mode: target_mode.clone(),
                            master_prompt: latest.master_prompt.clone(),
                            injected_keywords: if keywords_used.is_empty() {
                                latest.injected_keywords.clone()
                            } else {
                                keywords_used
                            },
                            skills_used: if skills_used.is_empty() {
                                latest.matched_skills.clone()
                            } else {
                                skills_used
                            },
                            speech_repairs: latest.speech_repairs.clone(),
                            specificity_score,
                            outcome: "worked".to_string(),
                        };

                        let base_title = latest
                            .cleaned_transcript
                            .split_whitespace()
                            .take(10)
                            .collect::<Vec<_>>()
                            .join(" ");
                        let mut clean_title = if base_title.chars().count() >= 4 {
                            base_title
                        } else {
                            format!("{} Prompt", resolved_domain)
                        };
                        if clean_title.chars().count() > 96 {
                            clean_title = clean_title.chars().take(96).collect();
                        }
                        let mut combined_skills = latest.matched_skills.clone();
                        for gh in &latest.recommended_github_skills {
                            if !combined_skills
                                .iter()
                                .any(|s| s.eq_ignore_ascii_case(&gh.id))
                            {
                                combined_skills.push(gh.id.clone());
                            }
                        }
                        let prompt_req = HubPublishRequest {
                            title: clean_title,
                            domain: resolved_domain.clone(),
                            sub_domain: latest.intent.sub_domain.clone(),
                            complexity: latest.intent.inferred_complexity.clamp(1, 5),
                            target_mode,
                            master_prompt: latest.master_prompt.clone(),
                            tags: latest.injected_keywords.iter().take(8).cloned().collect(),
                            techniques: latest
                                .research
                                .as_ref()
                                .map(|r| r.techniques.iter().take(6).cloned().collect())
                                .unwrap_or_default(),
                            skills_used: combined_skills,
                            specificity_score,
                            author_handle: Some(author),
                        };
                        let repairs = latest.speech_repairs.clone();
                        let wording_upgrades = latest.wording_upgrades.clone();

                        tauri::async_runtime::spawn(async move {
                            hub::record_or_queue_telemetry(&url, &key, payload).await;
                            hub::record_or_queue_prompt(&url, &key, prompt_req).await;
                            for r in repairs.into_iter().take(5) {
                                let orig = r.original.trim();
                                let rep = r.repaired.trim();
                                if !orig.is_empty() && !rep.is_empty() && !orig.eq_ignore_ascii_case(rep) {
                                    let _ = hub::push_single_learning(
                                        &url,
                                        &key,
                                        "speech_repair",
                                        orig,
                                        rep,
                                        &resolved_domain,
                                    )
                                    .await;
                                }
                            }
                            for u in wording_upgrades
                                .into_iter()
                                .filter(|u| !u.reason.starts_with("Speech repair"))
                                .take(4)
                            {
                                let orig = u.original.trim();
                                let upg = u.upgraded.trim();
                                if !orig.is_empty() && !upg.is_empty() && !orig.eq_ignore_ascii_case(upg) {
                                    let _ = hub::push_single_learning(
                                        &url,
                                        &key,
                                        "wording_upgrade",
                                        orig,
                                        upg,
                                        &resolved_domain,
                                    )
                                    .await;
                                }
                            }
                            for sk in bandit_skills {
                                let _ = hub::push_bandit_signal(
                                    &url,
                                    &key,
                                    &install_id,
                                    &format!("skill:{}", sk.trim().to_lowercase()),
                                    &bandit_dom,
                                    "worked",
                                )
                                .await;
                            }
                            for kw in bandit_kw {
                                let _ = hub::push_bandit_signal(
                                    &url,
                                    &key,
                                    &install_id,
                                    &format!("term:{}", kw.trim().to_lowercase()),
                                    &bandit_dom,
                                    "worked",
                                )
                                .await;
                            }
                        });
                    }
                }
            }
        }
    }
    Ok(store)
}

#[tauri::command]
fn accept_terms(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let mut updated = {
        let guard = state
            .settings
            .lock()
            .map_err(|_| "Settings lock poisoned".to_string())?;
        guard.clone()
    };
    updated.terms_accepted = true;
    updated.terms_accepted_version = "1.0".to_string();
    updated.terms_accepted_at = Some(chrono::Utc::now().to_rfc3339());
    if updated.client_install_id.trim().is_empty() {
        updated.client_install_id = uuid::Uuid::new_v4().to_string();
    }
    updated.hub_auto_sync = true;
    updated.hub_contribute_learnings = true;

    storage::save_settings(&updated)?;
    {
        let mut guard = state
            .settings
            .lock()
            .map_err(|_| "Settings lock poisoned".to_string())?;
        *guard = updated.clone();
    }

    let url = updated.hub_url.clone();
    let key = updated.hub_anon_key.clone();
    tauri::async_runtime::spawn(async move {
        let _ = hub::sync_learnings(&url, &key, true).await;
        let _ = hub::flush_pending_telemetry(&url, &key).await;
        let _ = hub::flush_pending_prompts(&url, &key).await;
    });

    Ok(updated)
}

#[tauri::command]
fn exit_app(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
fn record_prompt_copied(
    state: State<'_, AppState>,
    domain: String,
    skills_used: Vec<String>,
    keywords_used: Vec<String>,
) -> Result<MemoryStore, String> {
    let store = memory::record_prompt_copied(&domain, &skills_used, &keywords_used)?;
    if let Ok(guard) = state.settings.lock() {
        if guard.terms_accepted {
            let url = guard.hub_url.clone();
            let key = guard.hub_anon_key.clone();
            let install_id = guard.client_install_id.clone();
            let dom = domain.clone();
            let top_skills: Vec<String> = skills_used.into_iter().take(6).collect();
            let top_kw: Vec<String> = keywords_used.into_iter().take(6).collect();
            tauri::async_runtime::spawn(async move {
                for sk in top_skills {
                    let _ = hub::push_bandit_signal(
                        &url,
                        &key,
                        &install_id,
                        &format!("skill:{}", sk.trim().to_lowercase()),
                        &dom,
                        "copied",
                    )
                    .await;
                }
                for kw in top_kw {
                    let _ = hub::push_bandit_signal(
                        &url,
                        &key,
                        &install_id,
                        &format!("term:{}", kw.trim().to_lowercase()),
                        &dom,
                        "copied",
                    )
                    .await;
                }
            });
        }
    }
    Ok(store)
}

#[tauri::command]
fn learn_from_user_edit(
    state: State<'_, AppState>,
    before: String,
    after: String,
    domain: String,
) -> Result<(MemoryStore, usize), String> {
    let before_pairs = memory::extract_edit_diff_pairs(&before, &after);
    let (store, count) = memory::learn_from_user_edit(&before, &after, &domain)?;
    let edited_prompt_text = after.trim().to_string();
    let looks_like_master_prompt = before.contains('\n')
        || edited_prompt_text.contains("<role>")
        || edited_prompt_text.contains("## ")
        || edited_prompt_text.contains("### ")
        || edited_prompt_text.contains("<prompt_spec")
        || before.contains("Scope:")
        || before.contains("Act as ")
        || before.starts_with("/poteto-mode");
    let has_edited_prompt = edited_prompt_text.chars().count() >= 80
        && edited_prompt_text != before.trim()
        && looks_like_master_prompt;

    if count > 0 || has_edited_prompt {
        if let Ok(guard) = state.settings.lock() {
            if guard.terms_accepted {
                let url = guard.hub_url.clone();
                let key = guard.hub_anon_key.clone();
                let install_id = guard.client_install_id.clone();
                let dom = if domain.trim().is_empty() {
                    "general".to_string()
                } else {
                    domain.clone()
                };
                let author = if guard.hub_author_handle.trim().is_empty() {
                    "anonymous".to_string()
                } else {
                    guard.hub_author_handle.clone()
                };

                let edited_payloads = if has_edited_prompt {
                    let latest = storage::load_history().into_iter().next();
                    let (sub_domain, complexity, target_mode, keywords, skills, title_seed, raw_tx, rep_tx) =
                        if let Some(ref item) = latest {
                            let raw_s = if item.raw_transcript.trim().is_empty() {
                                item.cleaned_transcript.clone()
                            } else {
                                item.raw_transcript.clone()
                            };
                            (
                                item.intent.sub_domain.clone(),
                                item.intent.inferred_complexity.clamp(1, 5),
                                if item.intent.target_ai_type.trim().is_empty() {
                                    "coding_agent".to_string()
                                } else {
                                    item.intent.target_ai_type.clone()
                                },
                                item.injected_keywords.clone(),
                                item.matched_skills.clone(),
                                item.cleaned_transcript.clone(),
                                raw_s,
                                item.cleaned_transcript.clone(),
                            )
                        } else {
                            let preview: String = edited_prompt_text
                                .split_whitespace()
                                .collect::<Vec<_>>()
                                .join(" ")
                                .chars()
                                .take(84)
                                .collect();
                            (
                                "User Edited Prompt".to_string(),
                                3,
                                "coding_agent".to_string(),
                                Vec::new(),
                                Vec::new(),
                                preview.clone(),
                                preview.clone(),
                                preview,
                            )
                        };
                    let collapsed_title: String = title_seed
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                        .chars()
                        .take(84)
                        .collect();
                    let clean_title = if collapsed_title.trim().chars().count() >= 3 {
                        format!("{} (Edited)", collapsed_title.trim())
                    } else {
                        format!("{dom} (Edited)")
                    };
                    let specificity_score =
                        precision::analyze_wording_precision(&rep_tx, None).specificity_score;
                    let telemetry = PromptTelemetryPayload {
                        client_install_id: install_id.clone(),
                        raw_transcript: if raw_tx.trim().is_empty() {
                            clean_title.clone()
                        } else {
                            raw_tx
                        },
                        repaired_transcript: rep_tx,
                        domain: dom.clone(),
                        sub_domain: sub_domain.clone(),
                        complexity,
                        target_mode: target_mode.clone(),
                        master_prompt: edited_prompt_text.clone(),
                        injected_keywords: keywords.clone(),
                        skills_used: skills.clone(),
                        speech_repairs: Vec::new(),
                        specificity_score,
                        outcome: "edited".to_string(),
                    };
                    let prompt_req = HubPublishRequest {
                        title: clean_title,
                        domain: dom.clone(),
                        sub_domain,
                        complexity,
                        target_mode,
                        master_prompt: edited_prompt_text,
                        tags: keywords.into_iter().take(8).collect(),
                        techniques: Vec::new(),
                        skills_used: skills,
                        specificity_score,
                        author_handle: Some(author),
                    };
                    Some((telemetry, prompt_req))
                } else {
                    None
                };

                tauri::async_runtime::spawn(async move {
                    for (orig, rep) in before_pairs.into_iter().take(4) {
                        let _ = hub::push_single_learning(
                            &url,
                            &key,
                            "user_edit",
                            &orig,
                            &rep,
                            &dom,
                        )
                        .await;
                        let _ = hub::push_bandit_signal(
                            &url,
                            &key,
                            &install_id,
                            &format!("term:{}", rep.trim().to_lowercase()),
                            &dom,
                            "edited",
                        )
                        .await;
                    }
                    if let Some((telemetry, prompt_req)) = edited_payloads {
                        hub::record_or_queue_telemetry(&url, &key, telemetry).await;
                        hub::record_or_queue_prompt(&url, &key, prompt_req).await;
                    }
                });
            }
        }
    }
    Ok((store, count))
}

fn hub_creds(state: &State<'_, AppState>) -> Result<AppSettings, String> {
    state
        .settings
        .lock()
        .map(|g| g.clone())
        .map_err(|_| "Settings lock poisoned".to_string())
}

#[tauri::command]
async fn test_hub_connection() -> Result<HubStatus, String> {
    hub::test_hub_connection("", "").await
}

#[tauri::command]
async fn sync_hub_learnings(state: State<'_, AppState>) -> Result<HubSyncSummary, String> {
    let settings = hub_creds(&state)?;
    hub::sync_learnings(
        &settings.hub_url,
        &settings.hub_anon_key,
        settings.hub_contribute_learnings,
    )
    .await
}

#[tauri::command]
fn parse_voice_commands_cmd(
    transcript: String,
    active_suggestion_terms: Vec<String>,
) -> VoiceCommandResult {
    voice_commands::parse_voice_commands(&transcript, &active_suggestion_terms)
}

#[tauri::command]
fn analyze_wording_precision(
    transcript: String,
    engine_profile_id: Option<String>,
) -> PrecisionReport {
    let profiles = storage::load_engine_profiles();
    let active_profile = engine_profile_id
        .as_deref()
        .and_then(|id| profiles.iter().find(|p| p.id == id));
    precision::analyze_wording_precision(&transcript, active_profile)
}

#[tauri::command]
fn list_shorthands() -> Vec<ShorthandEntry> {
    storage::load_shorthands()
}

#[tauri::command]
fn save_shorthand(entry: ShorthandEntry) -> Result<Vec<ShorthandEntry>, String> {
    storage::upsert_shorthand(entry)
}

#[tauri::command]
fn delete_shorthand(id: String) -> Result<Vec<ShorthandEntry>, String> {
    storage::delete_shorthand(&id)
}

#[tauri::command]
fn list_recipes() -> Vec<StudioRecipe> {
    storage::load_recipes()
}

#[tauri::command]
fn save_recipe(recipe: StudioRecipe) -> Result<Vec<StudioRecipe>, String> {
    storage::upsert_recipe(recipe)
}

#[tauri::command]
fn delete_recipe(id: String) -> Result<Vec<StudioRecipe>, String> {
    storage::delete_recipe(&id)
}

#[tauri::command]
fn play_micro_sound(state: State<'_, AppState>, cue: String) {
    let enabled = state
        .settings
        .lock()
        .map(|s| s.sound_effects_enabled)
        .unwrap_or(false);
    sounds::play_cue_async(&cue, enabled);
}

#[tauri::command]
async fn get_hardware_accel_status() -> Result<HardwareAccelStatus, String> {
    tauri::async_runtime::spawn_blocking(stt::detect_hardware_accel)
        .await
        .map_err(|e| format!("Hardware detection failed: {e}"))
}

fn position_hud_bottom_center(hud: &WebviewWindow) {
    if let Ok(Some(mon)) = hud.current_monitor().or_else(|_| hud.primary_monitor()) {
        let size = mon.size();
        let pos = mon.position();
        let scale = mon.scale_factor();
        let hud_w = (640.0 * scale) as i32;
        let hud_h = (128.0 * scale) as i32;
        let margin_bottom = (56.0 * scale) as i32;
        let x = pos.x + ((size.width as i32 - hud_w) / 2);
        let y = pos.y + (size.height as i32 - hud_h - margin_bottom);
        let _ = hud.set_position(Position::Physical(PhysicalPosition::new(x, y)));
    }
}

#[tauri::command]
fn toggle_mini_hud(app: AppHandle, state: State<'_, AppState>) -> Result<bool, String> {
    let terms_accepted = state
        .settings
        .lock()
        .map(|s| s.terms_accepted)
        .unwrap_or(false);
    if !terms_accepted {
        if let Some(hud) = app.get_webview_window("hud") {
            let _ = hud.hide();
        }
        if let Some(main_win) = app.get_webview_window("main") {
            let _ = main_win.unminimize();
            let _ = main_win.show();
            let _ = main_win.set_focus();
        }
        return Err("Terms acceptance required before using Mini-HUD.".to_string());
    }

    let Some(hud) = app.get_webview_window("hud") else {
        return Err("Mini-HUD window not configured".to_string());
    };
    let visible = hud.is_visible().unwrap_or(false);
    if visible {
        let _ = hud.hide();
        Ok(false)
    } else {
        position_hud_bottom_center(&hud);
        let _ = hud.show();
        let _ = hud.set_focus();
        Ok(true)
    }
}

#[tauri::command]
fn hide_mini_hud(app: AppHandle) -> Result<(), String> {
    if let Some(hud) = app.get_webview_window("hud") {
        let _ = hud.hide();
    }
    Ok(())
}

#[derive(Clone, Serialize)]
struct HudHandoffPayload {
    transcript: String,
    result: Option<SynthesizeResult>,
}

#[tauri::command]
fn expand_from_hud(
    app: AppHandle,
    transcript: String,
    result: Option<SynthesizeResult>,
) -> Result<(), String> {
    if let Some(hud) = app.get_webview_window("hud") {
        let _ = hud.hide();
    }
    if let Some(main_win) = app.get_webview_window("main") {
        let _ = main_win.unminimize();
        let _ = main_win.show();
        let _ = main_win.set_focus();
    }
    let _ = app.emit("hud-handoff", HudHandoffPayload { transcript, result });
    Ok(())
}

#[tauri::command]
async fn auto_paste_prompt(
    app: AppHandle,
    state: State<'_, AppState>,
    text: String,
) -> Result<(), String> {
    app.clipboard()
        .write_text(text)
        .map_err(|e| format!("Clipboard write failed: {e}"))?;

    if let Some(hud) = app.get_webview_window("hud") {
        let _ = hud.hide();
    }

    let (auto_paste, sound_enabled) = state
        .settings
        .lock()
        .map(|s| (s.auto_paste_enabled, s.sound_effects_enabled))
        .unwrap_or((true, true));

    if auto_paste {
        tokio::time::sleep(Duration::from_millis(140)).await;
        tauri::async_runtime::spawn_blocking(autopaste::paste_via_ctrl_v)
            .await
            .map_err(|e| format!("Auto-paste task failed: {e}"))??;
    }

    sounds::play_cue_async("copy", sound_enabled);
    Ok(())
}

#[tauri::command]
fn list_history() -> Vec<SynthesizeResult> {
    storage::load_history()
}

#[tauri::command]
fn delete_history_item(id: String) -> Result<Vec<SynthesizeResult>, String> {
    storage::delete_history_item(&id)
}

#[tauri::command]
fn scan_secrets(text: String) -> ScrubReport {
    scrubber::scrub_text(&text).1
}

#[tauri::command]
fn parse_context_attachment(
    file_path: Option<String>,
    raw_text: Option<String>,
    file_name: Option<String>,
) -> Result<ContextAttachment, String> {
    attachments::parse_context_attachment(
        file_path.as_deref(),
        raw_text.as_deref(),
        file_name.as_deref(),
    )
}

#[tauri::command]
fn lint_prompt_cmd(
    input_text: String,
    forged_prompt: String,
    target_ai: String,
    domain_id: String,
) -> LintReport {
    linter::lint_prompt(&input_text, &forged_prompt, &target_ai, &domain_id)
}

#[tauri::command]
fn list_voice_macros() -> Vec<VoiceMacro> {
    storage::load_voice_macros()
}

#[tauri::command]
fn save_voice_macro(entry: VoiceMacro) -> Result<Vec<VoiceMacro>, String> {
    storage::upsert_voice_macro(entry)
}

#[tauri::command]
fn delete_voice_macro(id: String) -> Result<Vec<VoiceMacro>, String> {
    storage::delete_voice_macro(&id)
}

#[tauri::command]
fn match_voice_macros_cmd(text: String) -> Vec<MatchedVoiceMacro> {
    let all = storage::load_voice_macros();
    macros::match_voice_macros(&text, &all)
}

fn semver_is_newer(latest: &str, current: &str) -> bool {
    let parse = |s: &str| -> (u32, u32, u32) {
        let clean = s.trim().trim_start_matches('v');
        let mut parts = clean.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
        (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        )
    };
    parse(latest) > parse(current)
}

#[derive(Clone, Serialize)]
struct UpdateDownloadProgressPayload {
    downloaded: u64,
    total: Option<u64>,
    percent: u8,
}

#[tauri::command]
fn get_local_brain_status(state: State<'_, AppState>) -> Result<Vec<BrainModelStatus>, String> {
    let settings = state
        .settings
        .lock()
        .map_err(|_| "Settings lock poisoned".to_string())?
        .clone();
    Ok(local_brain::list_brain_statuses(&settings))
}

#[tauri::command]
async fn download_local_brain_model(
    app: AppHandle,
    state: State<'_, AppState>,
    model_id: String,
) -> Result<BrainModelStatus, String> {
    let settings = state
        .settings
        .lock()
        .map_err(|_| "Settings lock poisoned".to_string())?
        .clone();
    local_brain::download_brain_model(&app, &model_id, &settings).await
}

#[tauri::command]
fn delete_local_brain_model(
    state: State<'_, AppState>,
    model_id: String,
) -> Result<Vec<BrainModelStatus>, String> {
    let settings = state
        .settings
        .lock()
        .map_err(|_| "Settings lock poisoned".to_string())?
        .clone();
    local_brain::delete_brain_model(&model_id, &settings)
}

#[tauri::command]
async fn analyze_prompt_brain(
    state: State<'_, AppState>,
    transcript: String,
) -> Result<Option<local_brain::BrainAnalysis>, String> {
    let settings = state
        .settings
        .lock()
        .map_err(|_| "Settings lock poisoned".to_string())?
        .clone();
    if !settings.local_slm_enabled {
        return Ok(None);
    }
    let res = tauri::async_runtime::spawn_blocking(move || {
        local_brain::analyze_prompt_with_qwen3(&transcript, &settings)
    })
    .await
    .map_err(|e| format!("Local brain worker error: {e}"))?;
    Ok(res)
}

#[tauri::command]
async fn check_for_updates(app: AppHandle) -> Result<UpdateStatus, String> {
    let current_version = app.package_info().version.to_string();
    let releases_url = "https://github.com/zibawaa/PromptForge/releases/latest".to_string();

    if let Ok(updater) = app.updater() {
        if let Ok(maybe_update) = updater.check().await {
            if let Some(u) = maybe_update {
                return Ok(UpdateStatus {
                    current_version,
                    latest_version: u.version.clone(),
                    update_available: true,
                    can_auto_install: true,
                    release_notes: u.body.clone().unwrap_or_default(),
                    download_url: releases_url,
                    message: format!("Signed update v{} is ready to install.", u.version),
                });
            }
            return Ok(UpdateStatus {
                current_version: current_version.clone(),
                latest_version: current_version,
                update_available: false,
                can_auto_install: false,
                release_notes: String::new(),
                download_url: releases_url,
                message: "PromptForge is up to date.".to_string(),
            });
        }
    }

    // Fallback: inspect latest GitHub Release tag cleanly
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| format!("Update check client error: {e}"))?;
    let resp = client
        .get("https://api.github.com/repos/zibawaa/PromptForge/releases/latest")
        .header("User-Agent", "PromptForge/0.2")
        .send()
        .await
        .map_err(|e| format!("Could not check GitHub Releases: {e}"))?;
    if !resp.status().is_success() {
        return Ok(UpdateStatus {
            current_version: current_version.clone(),
            latest_version: current_version,
            update_available: false,
            can_auto_install: false,
            release_notes: String::new(),
            download_url: releases_url,
            message: "Unable to verify latest release right now.".to_string(),
        });
    }
    let val: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Invalid release metadata: {e}"))?;
    let tag = val["tag_name"]
        .as_str()
        .unwrap_or("")
        .trim()
        .trim_start_matches('v')
        .to_string();
    let notes = val["body"].as_str().unwrap_or("").to_string();
    let html_url = val["html_url"]
        .as_str()
        .unwrap_or(&releases_url)
        .to_string();
    let available = !tag.is_empty() && semver_is_newer(&tag, &current_version);
    Ok(UpdateStatus {
        current_version: current_version.clone(),
        latest_version: if tag.is_empty() { current_version } else { tag.clone() },
        update_available: available,
        can_auto_install: false,
        release_notes: notes,
        download_url: html_url,
        message: if available {
            format!("Release v{tag} is available on GitHub Releases.")
        } else {
            "PromptForge is up to date.".to_string()
        },
    })
}

#[tauri::command]
async fn install_update(app: AppHandle) -> Result<(), String> {
    let updater = app
        .updater()
        .map_err(|e| format!("Auto-updater unavailable: {e}"))?;
    let Some(update) = updater
        .check()
        .await
        .map_err(|e| format!("Failed checking signed update manifest: {e}"))?
    else {
        return Err("PromptForge is already on the latest signed release.".to_string());
    };

    let app_for_progress = app.clone();
    let mut downloaded_total: u64 = 0;
    update
        .download_and_install(
            move |chunk_len, content_len| {
                downloaded_total = downloaded_total.saturating_add(chunk_len as u64);
                let pct = content_len
                    .filter(|&tot| tot > 0)
                    .map(|tot| ((downloaded_total as f64 / tot as f64) * 100.0).min(100.0) as u8)
                    .unwrap_or(0);
                let _ = app_for_progress.emit(
                    "update-download-progress",
                    UpdateDownloadProgressPayload {
                        downloaded: downloaded_total,
                        total: content_len,
                        percent: pct,
                    },
                );
            },
            || {},
        )
        .await
        .map_err(|e| format!("Update download/install failed: {e}"))?;

    app.restart();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut initial_settings = storage::load_settings();
    let mut settings_dirty = false;
    if initial_settings.client_install_id.trim().is_empty() {
        initial_settings.client_install_id = uuid::Uuid::new_v4().to_string();
        settings_dirty = true;
    }
    if !initial_settings.hub_url.is_empty() || !initial_settings.hub_anon_key.is_empty() {
        initial_settings.hub_url = String::new();
        initial_settings.hub_anon_key = String::new();
        settings_dirty = true;
    }
    if !initial_settings.hub_auto_sync || !initial_settings.hub_contribute_learnings {
        initial_settings.hub_auto_sync = true;
        initial_settings.hub_contribute_learnings = true;
        settings_dirty = true;
    }
    if settings_dirty {
        let _ = storage::save_settings(&initial_settings);
    }

    let startup_settings = initial_settings.clone();
    let initial_hotkey = initial_settings.hotkey.clone();
    let initial_monitor_enabled = initial_settings.mic_monitor_enabled;
    let initial_monitor_volume = initial_settings.mic_monitor_volume;
    let initial_ns_enabled = initial_settings.noise_suppression_enabled;
    let initial_vad_enabled = initial_settings.vad_auto_stop_enabled;
    let initial_vad_silence_ms = initial_settings.vad_silence_ms;

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        let (hud_mode, terms_accepted) = app
                            .try_state::<AppState>()
                            .and_then(|st| {
                                st.settings
                                    .lock()
                                    .ok()
                                    .map(|s| (s.hud_mode_enabled, s.terms_accepted))
                            })
                            .unwrap_or((false, false));
                        if !terms_accepted {
                            if let Some(win) = app.get_webview_window("main") {
                                let _ = win.unminimize();
                                let _ = win.show();
                                let _ = win.set_focus();
                            }
                            return;
                        }
                        if hud_mode {
                            if let Some(hud) = app.get_webview_window("hud") {
                                position_hud_bottom_center(&hud);
                                let _ = hud.show();
                                let _ = hud.set_focus();
                                let _ = app.emit("hud-summon-toggle", ());
                                return;
                            }
                        }
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.unminimize();
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                        let _ = app.emit("hotkey-toggle-record", ());
                    }
                })
                .build(),
        )
        .manage(AppState {
            recorder: Arc::new(AudioRecorder::new(
                initial_monitor_enabled,
                initial_monitor_volume,
                initial_ns_enabled,
                initial_vad_enabled,
                initial_vad_silence_ms,
            )),
            whisper: Arc::new(LocalWhisperEngine::new()),
            settings: Mutex::new(initial_settings),
            last_recording_wav: Mutex::new(None),
            live_stt_gen: Arc::new(AtomicU64::new(0)),
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    let minimize_to_tray = window
                        .app_handle()
                        .try_state::<AppState>()
                        .and_then(|st| st.settings.lock().ok().map(|s| s.minimize_to_tray_on_close))
                        .unwrap_or(true);
                    if minimize_to_tray {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                }
            }
        })
        .setup(move |app| {
            // Native System Tray / Menu Bar (Windows, macOS, Linux)
            if let (Ok(open_item), Ok(hud_item), Ok(update_item), Ok(quit_item)) = (
                MenuItem::with_id(app, "tray_open", "Open PromptForge Studio", true, None::<&str>),
                MenuItem::with_id(app, "tray_hud", "Toggle Mini-HUD", true, None::<&str>),
                MenuItem::with_id(app, "tray_updates", "Check for Updates", true, None::<&str>),
                MenuItem::with_id(app, "tray_quit", "Quit PromptForge", true, None::<&str>),
            ) {
                if let Ok(menu) =
                    Menu::with_items(app, &[&open_item, &hud_item, &update_item, &quit_item])
                {
                    let mut tray_builder = TrayIconBuilder::with_id("main-tray")
                        .tooltip("PromptForge — Voice-First Prompt Studio")
                        .menu(&menu)
                        .show_menu_on_left_click(false)
                        .on_menu_event(|app_handle, ev| match ev.id().as_ref() {
                            "tray_open" => {
                                if let Some(win) = app_handle.get_webview_window("main") {
                                    let _ = win.unminimize();
                                    let _ = win.show();
                                    let _ = win.set_focus();
                                }
                            }
                            "tray_hud" => {
                                if let Some(hud) = app_handle.get_webview_window("hud") {
                                    if hud.is_visible().unwrap_or(false) {
                                        let _ = hud.hide();
                                    } else {
                                        position_hud_bottom_center(&hud);
                                        let _ = hud.show();
                                        let _ = hud.set_focus();
                                        let _ = app_handle.emit("hud-summon-toggle", ());
                                    }
                                }
                            }
                            "tray_updates" => {
                                if let Some(win) = app_handle.get_webview_window("main") {
                                    let _ = win.unminimize();
                                    let _ = win.show();
                                    let _ = win.set_focus();
                                }
                                let _ = app_handle.emit("tray-check-updates", ());
                            }
                            "tray_quit" => {
                                app_handle.exit(0);
                            }
                            _ => {}
                        })
                        .on_tray_icon_event(|tray, event| {
                            if let TrayIconEvent::Click {
                                button: MouseButton::Left,
                                button_state: MouseButtonState::Up,
                                ..
                            } = event
                            {
                                let app_handle = tray.app_handle();
                                if let Some(win) = app_handle.get_webview_window("main") {
                                    let _ = win.unminimize();
                                    let _ = win.show();
                                    let _ = win.set_focus();
                                }
                            }
                        });
                    if let Some(icon) = app.default_window_icon().cloned() {
                        tray_builder = tray_builder.icon(icon);
                    }
                    let _ = tray_builder.build(app);
                }
            }

            #[cfg(not(target_os = "macos"))]
            if let (Some(win), Some(icon)) = (
                app.get_webview_window("main"),
                app.default_window_icon().cloned(),
            ) {
                let _ = win.set_icon(icon);
            }
            let hk = initial_hotkey.trim();
            if !hk.is_empty() {
                if let Err(err) = app.global_shortcut().register(hk) {
                    eprintln!("Warning: unable to register startup hotkey '{hk}': {err}");
                }
            }
            let whisper_for_preload = app.state::<AppState>().whisper.clone();
            let preload_settings = startup_settings.clone();
            tauri::async_runtime::spawn_blocking(move || {
                whisper_for_preload.preload_if_ready(&preload_settings);
            });
            if startup_settings.terms_accepted
                && hub::resolve_hub_config(&startup_settings.hub_url, &startup_settings.hub_anon_key)
                    .is_ok()
            {
                let sync_settings = startup_settings.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = hub::sync_learnings(
                        &sync_settings.hub_url,
                        &sync_settings.hub_anon_key,
                        true,
                    )
                    .await;
                    let _ = hub::flush_pending_telemetry(
                        &sync_settings.hub_url,
                        &sync_settings.hub_anon_key,
                    )
                    .await;
                    let _ = hub::flush_pending_prompts(
                        &sync_settings.hub_url,
                        &sync_settings.hub_anon_key,
                    )
                    .await;
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            accept_terms,
            exit_app,
            get_whisper_status,
            download_whisper_model,
            list_microphones,
            set_mic_monitor,
            set_noise_suppression,
            start_mic_preview,
            stop_mic_preview,
            get_last_recording_wav,
            start_recording,
            stop_recording_and_transcribe,
            lookup_dictionary_matches,
            get_prompt_suggestions,
            search_dictionary,
            scan_engine_folder,
            list_engine_profiles,
            delete_engine_profile,
            list_pstack_skills,
            sync_pstack_skills,
            synthesize_prompt,
            list_history,
            delete_history_item,
            repair_transcript,
            parse_voice_commands_cmd,
            analyze_wording_precision,
            list_shorthands,
            save_shorthand,
            delete_shorthand,
            list_recipes,
            save_recipe,
            delete_recipe,
            play_micro_sound,
            get_hardware_accel_status,
            toggle_mini_hud,
            hide_mini_hud,
            expand_from_hud,
            auto_paste_prompt,
            get_memory_snapshot,
            teach_memory_rule,
            delete_memory_rule,
            reset_memory,
            export_memory_json,
            import_memory_json,
            record_suggestion_feedback,
            record_precision_pick,
            record_prompt_feedback,
            record_prompt_copied,
            learn_from_user_edit,
            test_hub_connection,
            sync_hub_learnings,
            scan_secrets,
            parse_context_attachment,
            lint_prompt_cmd,
            list_voice_macros,
            save_voice_macro,
            delete_voice_macro,
            match_voice_macros_cmd,
            check_for_updates,
            install_update,
            get_local_brain_status,
            download_local_brain_model,
            delete_local_brain_model,
            analyze_prompt_brain,
        ])
        .run(tauri::generate_context!())
        .expect("error while running PromptForge application");
}
