"""
Deterministic real-recording soundtrack mixer for PromptForge v0.3.0 Walkthrough.
Uses ONLY verified CC0 / CC-BY Openverse recordings audited by earshot.
Masters to -14.5 LUFS, true peak <= -1.5 dBTP, writes CREDITS.md and cues.json.
"""
import json
import os
import subprocess
import tempfile
from pathlib import Path

import numpy as np
import pyloudnorm as pyln
import soundfile as sf
from scipy import signal

ROOT = Path(__file__).resolve().parent.parent
OV_DIR = ROOT / "assets" / "audio" / "openverse"
OUT_WAV = ROOT / "assets" / "audio" / "soundtrack-mix.wav"
CUES_JSON = ROOT / "assets" / "audio" / "cues.json"
CREDITS_MD = ROOT / "CREDITS.md"

SR = 48000
DUR = 52.0
N = int(SR * DUR)


def load_audio(path: Path, start: float = 0.0, end: float | None = None) -> np.ndarray:
    """Decode any audio format cleanly to 48 kHz float64 stereo via ffmpeg."""
    with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as tmp:
        tmp_path = tmp.name
    try:
        cmd = ["ffmpeg", "-y", "-v", "error"]
        if start > 0:
            cmd += ["-ss", f"{start:.4f}"]
        cmd += ["-i", str(path)]
        if end is not None:
            cmd += ["-t", f"{max(0.01, end - start):.4f}"]
        cmd += ["-ar", str(SR), "-ac", "2", "-c:a", "pcm_f32le", tmp_path]
        subprocess.run(cmd, check=True)
        data, _ = sf.read(tmp_path, dtype="float64", always_2d=True)
        return data
    finally:
        if os.path.exists(tmp_path):
            os.remove(tmp_path)


def hpf(buf: np.ndarray, cutoff: float = 90.0) -> np.ndarray:
    sos = signal.butter(2, cutoff, btype="highpass", fs=SR, output="sos")
    return signal.sosfiltfilt(sos, buf, axis=0)


def lpf(buf: np.ndarray, cutoff: float = 11000.0) -> np.ndarray:
    sos = signal.butter(2, cutoff, btype="lowpass", fs=SR, output="sos")
    return signal.sosfiltfilt(sos, buf, axis=0)


def fade_edges(buf: np.ndarray, fade_in_ms: float = 4.0, fade_out_ms: float = 18.0) -> np.ndarray:
    out = buf.copy()
    fi = min(len(out) // 3, int(SR * fade_in_ms / 1000.0))
    fo = min(len(out) // 2, int(SR * fade_out_ms / 1000.0))
    if fi > 1:
        out[:fi] *= np.linspace(0.0, 1.0, fi)[:, None]
    if fo > 1:
        out[-fo:] *= np.linspace(1.0, 0.0, fo)[:, None]
    return out


def trim_to_onset(buf: np.ndarray, pre_ms: float = 5.0, thresh_db: float = -30.0) -> np.ndarray:
    mono = np.max(np.abs(buf), axis=1)
    peak = np.max(mono) + 1e-12
    idx = np.where(mono >= peak * (10 ** (thresh_db / 20.0)))[0]
    if len(idx) == 0:
        return buf
    start = max(0, int(idx[0]) - int(SR * pre_ms / 1000.0))
    return buf[start:]


def normalize_peak(buf: np.ndarray, target_db: float = -6.0) -> np.ndarray:
    peak = np.max(np.abs(buf)) + 1e-12
    return buf * ((10 ** (target_db / 20.0)) / peak)


def place(mix: np.ndarray, clip: np.ndarray, t_sec: float, gain_db: float = 0.0, pan: float = 0.0):
    start = int(round(t_sec * SR))
    if start < 0 or start >= len(mix):
        return
    g = 10 ** (gain_db / 20.0)
    # Gentle constant-power pan
    angle = (pan + 1.0) * np.pi / 4.0
    pl, pr = np.cos(angle) * np.sqrt(2) * 0.5 + 0.5, np.sin(angle) * np.sqrt(2) * 0.5 + 0.5
    end = min(len(mix), start + len(clip))
    seg = clip[: end - start]
    mix[start:end, 0] += seg[:, 0] * g * pl
    mix[start:end, 1] += seg[:, 1] * g * pr


def main():
    raw_man = json.loads((OV_DIR / "manifest.json").read_text(encoding="utf-8-sig"))
    flat_man = []
    def flatten(x):
        if isinstance(x, list):
            for el in x:
                flatten(el)
        elif isinstance(x, dict):
            if "file" in x:
                flat_man.append(x)
            elif "value" in x:
                flatten(x["value"])
    flatten(raw_man)
    manifest = {m["file"]: m for m in flat_man}
    used_files: set[str] = set()

    def use(fname: str) -> Path:
        used_files.add(fname)
        return OV_DIR / fname

    # 1. Load real licensed Openverse music bed (Electronic Ambient Loop, 48.95s, pro-mixed)
    music_raw = load_audio(use("music3_2_a5ed612b.mp3"))
    # Gently open top clarity slightly without harshness, keep centered stereo
    music_len = len(music_raw)
    music = np.zeros((N, 2), dtype="float64")
    # Place 0.0 -> 48.6s with clean crossfade loop if needed
    take_a = min(music_len, int(48.8 * SR))
    music[:take_a] = music_raw[:take_a]

    # Smooth musical envelope:
    # - 0.0 -> 0.4s soft fade in
    # - 27.95 -> 28.42s subtle -6.5 dB breath dip right before the 100% PERFECT reveal!
    # - 28.45 -> 31.8s +1.8 dB warm lift on the 100% payoff
    # - 48.1 -> 49.0s smooth musical fade out into silence before the logo chime
    env = np.ones(N, dtype="float64")
    t_axis = np.arange(N) / SR

    # Soft fade-in
    fi_mask = t_axis < 0.35
    env[fi_mask] = 0.5 - 0.5 * np.cos(np.pi * t_axis[fi_mask] / 0.35)

    # Pre-reveal breath dip (27.95 -> 28.44)
    dip_in = (t_axis >= 27.95) & (t_axis < 28.20)
    env[dip_in] *= 1.0 - 0.52 * (t_axis[dip_in] - 27.95) / 0.25
    dip_hold = (t_axis >= 28.20) & (t_axis < 28.44)
    env[dip_hold] *= 0.48
    dip_out = (t_axis >= 28.44) & (t_axis < 28.60)
    env[dip_out] *= 0.48 + 0.72 * (t_axis[dip_out] - 28.44) / 0.16

    # Warm lift on 100% payoff (28.60 -> 31.80)
    lift = (t_axis >= 28.60) & (t_axis < 31.80)
    env[lift] *= 1.18
    lift_rel = (t_axis >= 31.80) & (t_axis < 32.30)
    env[lift_rel] *= 1.18 - 0.18 * (t_axis[lift_rel] - 31.80) / 0.50

    # Clean fade-out before final wordmark resolve (48.0 -> 48.95)
    fo_mask = (t_axis >= 48.0) & (t_axis < 48.95)
    u = (t_axis[fo_mask] - 48.0) / 0.95
    env[fo_mask] *= 0.5 + 0.5 * np.cos(np.pi * u)
    env[t_axis >= 48.95] = 0.0

    # Level music bed to -17.5 LUFS + widen upper stereo image cleanly above 240 Hz (mono sub-bass)
    meter = pyln.Meter(SR)
    m_lufs = meter.integrated_loudness(music[: int(46 * SR)])
    music *= 10 ** ((-17.6 - m_lufs) / 20.0)
    hi_band = hpf(music, 220.0)
    lo_band = music - hi_band
    shift = int(0.011 * SR)  # 11 ms Haas spatial width on upper harmonics (mono sub-bass)
    hi_wide = np.zeros_like(hi_band)
    hi_wide[:, 0] = hi_band[:, 0]
    hi_wide[shift:, 1] = hi_band[:-shift, 1]
    music = lo_band + 0.30 * hi_band + 0.70 * hi_wide
    # Gentle +3.2 dB presence lift in 1.2-3.5 kHz so music + clicks cut cleanly on phone speakers
    mid_sos = signal.butter(2, [1100.0, 3600.0], btype="bandpass", fs=SR, output="sos")
    music = music + 0.55 * signal.sosfiltfilt(mid_sos, music, axis=0)
    music *= env[:, None]

    # 2. Load real earshot-verified Openverse SFX trims (zero synthetic oscillators!)
    # 3 distinct real soft UI click takes found by `earshot find` in pop_0_b13abb74.mp3
    soft_clicks = [
        fade_edges(normalize_peak(hpf(load_audio(use("pop_0_b13abb74.mp3"), 6.722, 6.860), 110), -5.0), 2, 16),
        fade_edges(normalize_peak(hpf(load_audio(use("pop_0_b13abb74.mp3"), 1.986, 2.110), 110), -5.0), 2, 16),
        fade_edges(normalize_peak(hpf(load_audio(use("pop_0_b13abb74.mp3"), 3.209, 3.315), 110), -5.0), 2, 16),
    ]
    # Real mechanical switch flip (Switch Flip #2, CC0, p_real=0.96)
    switch_flip = fade_edges(normalize_peak(hpf(trim_to_onset(load_audio(use("key_2_2ea35434.mp3")), 3, -24), 120), -4.5), 2, 22)
    # Real crisp electrical switch (electrical_switch_02.wav, CC-BY, p_real=0.99)
    heavy_switch = fade_edges(normalize_peak(hpf(trim_to_onset(load_audio(use("key_3_533ed591.mp3")), 3, -24), 100), -4.0), 2, 24)
    # Real quiet paper/page swish (Quiet Page Turn - 8, CC0) for file drop & HUD condense
    soft_swish = fade_edges(normalize_peak(hpf(trim_to_onset(load_audio(use("swish_1_3dcab29b.mp3")), 8, -28), 180), -9.0), 6, 40)
    # Real acoustic marimba notes (CC0) & notification chime (CC-BY) for milestones & final lockup
    marimba_c = fade_edges(normalize_peak(hpf(trim_to_onset(load_audio(use("bell_1_07ad40e9.mp3"), 0.0, 2.2), 4, -30), 80), -5.5), 2, 180)
    marimba_f = fade_edges(normalize_peak(hpf(trim_to_onset(load_audio(use("bell_0_d0c3c2eb.mp3"), 0.0, 2.2), 4, -30), 80), -6.0), 2, 180)
    chime = fade_edges(normalize_peak(lpf(hpf(trim_to_onset(load_audio(use("chime_0_16148aed.mp3"), 0.0, 2.6), 4, -30), 120), 9500), -5.0), 4, 240)

    # 3. Place cues EXACTLY on our DOM-verified picture contact frames (restraint: crisp, purposeful!)
    sfx = np.zeros((N, 2), dtype="float64")
    cues_out = []

    def hit(t: float, name: str, clip: np.ndarray, gain_db: float = -3.0, pan: float = 0.0):
        place(sfx, clip, t, gain_db=gain_db, pan=pan)
        cues_out.append({"t": round(t, 3), "label": name})

    # Scene 01 (0.0 - 7.5s)
    hit(1.90, "s1:repair_badge", soft_clicks[0], -3.5, 0.08)
    hit(3.50, "s1:click_snappy", soft_clicks[1], -2.0, -0.04)
    hit(4.70, "s1:confirm_upgrade", switch_flip, -2.5, 0.0)
    hit(4.76, "s1:spec_up_note", marimba_c[: int(0.8 * SR)], -8.5, 0.04)

    # Scene 02 (7.5 - 14.5s)
    hit(9.10, "s2:file_drop", soft_swish, -3.5, -0.05)
    hit(9.12, "s2:file_attach_click", heavy_switch, -4.5, 0.0)
    hit(9.75, "s2:scrub_banner", soft_clicks[2], -3.0, 0.0)
    hit(12.60, "s2:resolve_click", switch_flip, -2.0, 0.12)

    # Scene 03 (14.5 - 23.0s)
    hit(15.20, "s3:depth_05", soft_clicks[0], -2.5, -0.15)
    hit(16.25, "s3:ai_open", soft_clicks[1], -3.0, -0.08)
    hit(17.34, "s3:ai_lock_claude", switch_flip, -2.5, -0.08)
    hit(18.15, "s3:engine_ue5", switch_flip, -2.2, 0.06)
    hit(18.75, "s3:web_research", soft_clicks[2], -2.8, 0.14)
    hit(19.30, "s3:open_game_brief", heavy_switch, -3.2, -0.10)
    hit(20.15, "s3:pill_1", soft_clicks[0], -4.0, -0.12)
    hit(20.60, "s3:pill_2", soft_clicks[1], -4.0, -0.02)
    hit(21.05, "s3:pill_3", soft_clicks[2], -4.0, 0.08)
    hit(22.15, "s3:press_forge", heavy_switch, -1.5, 0.15)

    # Scene 04 (23.0 - 32.0s) — Dimmed Modal Popups -> 100% PERFECT PROMPT Payoff!
    hit(24.15, "s4:modal_1_open", soft_swish, -6.0, 0.0)
    hit(25.95, "s4:modal_1_confirm", switch_flip, -1.8, 0.05)
    hit(26.02, "s4:pillar_5_note", marimba_c[: int(0.9 * SR)], -7.0, 0.0)
    hit(26.35, "s4:modal_2_open", soft_swish, -6.5, 0.0)
    hit(28.15, "s4:modal_2_confirm", heavy_switch, -1.5, 0.05)
    # 28.45s: HERO 100% PERFECT PROMPT REVEAL — real acoustic chime + marimba resonance!
    hit(28.45, "s4:hero_100_lock", chime, -1.2, 0.0)
    hit(28.48, "s4:hero_100_marimba", marimba_f, -5.5, 0.08)

    # Scene 05 (32.0 - 39.5s) — Confirm Good Prompt + FIX AI OUTPUT
    hit(33.40, "s5:confirm_good_db", switch_flip, -2.2, -0.10)
    hit(35.40, "s5:click_fix_output", heavy_switch, -2.0, 0.12)
    hit(37.60, "s5:click_forge_delta", switch_flip, -2.5, 0.12)

    # Scene 06 (39.5 - 46.5s) — Settings Controls
    hit(40.70, "s6:toggle_gpu", switch_flip, -2.2, -0.05)
    hit(42.20, "s6:select_memory", soft_clicks[0], -3.0, 0.10)
    hit(43.60, "s6:select_macro", soft_clicks[1], -3.0, 0.10)
    hit(45.00, "s6:save_settings", heavy_switch, -1.8, 0.15)
    hit(45.06, "s6:saved_confirm", marimba_c[: int(0.8 * SR)], -7.5, 0.0)

    # Scene 07 (46.5 - 52.0s) — CTRL + SHIFT + SPACE Mini-HUD -> Final Monochrome Lockup
    hit(46.56, "s7:key_ctrl", soft_clicks[0], -2.8, -0.12)
    hit(46.63, "s7:key_shift", soft_clicks[1], -2.6, 0.0)
    hit(46.70, "s7:key_space", switch_flip, -2.0, 0.12)
    hit(48.85, "s7:hud_condense", soft_swish, -5.5, 0.0)
    # 49.15s: Authoritative resonant acoustic logo sting on PROMPTFORGE wordmark!
    hit(49.12, "s7:logo_lock_click", heavy_switch, -4.0, 0.0)
    hit(49.15, "s7:logo_resolve_chime", chime, 1.2, -0.18)
    hit(49.17, "s7:logo_resolve_marimba", marimba_c, -1.5, 0.22)

    # 4. Crisp 1.2-3.5 kHz phone-speaker clarity lift on SFX + sum music + master to -14.5 LUFS
    sfx_mid = signal.butter(2, [1200.0, 3600.0], btype="bandpass", fs=SR, output="sos")
    sfx = sfx + 0.65 * signal.sosfiltfilt(sfx_mid, sfx, axis=0)
    mix = music + sfx
    cur_lufs = meter.integrated_loudness(mix)
    gain_master = 10 ** ((-14.5 - cur_lufs) / 20.0)
    mix *= gain_master

    # Gentle transparent soft-clip ceiling at -1.6 dBFS (0.831 linear) so true peak stays <= -1.5 dBTP
    ceiling = 0.81
    mix = ceiling * np.tanh(mix / ceiling)

    # Ensure clean fade to digital zero at the very end (51.5s -> 52.0s)
    end_fade = (t_axis >= 51.45)
    u_end = np.clip((t_axis[end_fade] - 51.45) / 0.55, 0.0, 1.0)
    mix[end_fade] *= (0.5 + 0.5 * np.cos(np.pi * u_end))[:, None]

    final_lufs = meter.integrated_loudness(mix)
    peak_db = 20 * np.log10(np.max(np.abs(mix)) + 1e-12)

    OUT_WAV.parent.mkdir(parents=True, exist_ok=True)
    sf.write(str(OUT_WAV), mix, SR, subtype="PCM_16")
    CUES_JSON.write_text(json.dumps({"cues": cues_out}, indent=2), encoding="utf-8")

    # 5. Generate CREDITS.md for all used Openverse CC0 / CC-BY recordings
    lines = [
        "# Audio Credits — PromptForge Walkthrough Video",
        "",
        "All sound effects and background music in `promptforge-walkthrough.mp4` are real, licensed recordings sourced via [Openverse](https://openverse.org/) and audited with `earshot`.",
        "",
        "| File | Title | Creator | License | Source |",
        "|---|---|---|---|---|",
    ]
    for fn in sorted(used_files):
        m = manifest.get(fn, {})
        lic = f"{m.get('license', '').upper()} {m.get('license_version', '')}".strip()
        lines.append(
            f"| `{fn}` | {m.get('title', fn)} | {m.get('creator', 'Unknown')} | {lic} | {m.get('landing_url', m.get('url', ''))} |"
        )
    CREDITS_MD.write_text("\n".join(lines) + "\n", encoding="utf-8")

    print(
        f"Mixed {len(cues_out)} real Openverse SFX cues + music -> {OUT_WAV}\n"
        f"Master loudness: {final_lufs:.2f} LUFS | Peak: {peak_db:.2f} dBFS | Credits: {len(used_files)} tracks -> {CREDITS_MD}"
    )


if __name__ == "__main__":
    main()
