// Deterministic 48 kHz Stereo Studio Soundtrack + Tactile UI Foley for PromptForge v0.2.0
// Zero external dependencies — writes 16-bit PCM WAV with shared subtle room tail.
import fs from "node:fs";
import path from "node:path";

const SR = 48000;
const DURATION = 52.0;
const NUM_SAMPLES = Math.floor(SR * DURATION);
const L = new Float32Array(NUM_SAMPLES);
const R = new Float32Array(NUM_SAMPLES);

// Deterministic PRNG (xorshift32) so every render is bit-identical
let seed = 0x51a7f23d;
function rand() {
  seed ^= seed << 13;
  seed ^= seed >>> 17;
  seed ^= seed << 5;
  return ((seed >>> 0) / 4294967296) * 2 - 1;
}

function addStereo(idx, vl, vr) {
  if (idx >= 0 && idx < NUM_SAMPLES) {
    L[idx] += vl;
    R[idx] += vr;
  }
}

// Soft low-pass one-pole filter helper
function lowpassNoise(len, cutoffHz) {
  const out = new Float32Array(len);
  const rc = 1 / (2 * Math.PI * cutoffHz);
  const dt = 1 / SR;
  const alpha = dt / (rc + dt);
  let prev = 0;
  for (let i = 0; i < len; i++) {
    prev = prev + alpha * (rand() - prev);
    out[i] = prev;
  }
  return out;
}

// High-pass helper on a buffer
function highpass(buf, cutoffHz) {
  const out = new Float32Array(buf.length);
  const rc = 1 / (2 * Math.PI * cutoffHz);
  const dt = 1 / SR;
  const alpha = rc / (rc + dt);
  let prevIn = 0;
  let prevOut = 0;
  for (let i = 0; i < buf.length; i++) {
    prevOut = alpha * (prevOut + buf[i] - prevIn);
    prevIn = buf[i];
    out[i] = prevOut;
  }
  return out;
}

// Soft warm synth pluck / Rhodes-like harmonic tone
function addTone(tSec, durSec, freq, amp, pan = 0, warmth = 0.25) {
  const start = Math.floor(tSec * SR);
  const len = Math.floor(durSec * SR);
  const panL = Math.cos(((pan + 1) * Math.PI) / 4);
  const panR = Math.sin(((pan + 1) * Math.PI) / 4);
  const attack = Math.min(0.012, durSec * 0.15);
  for (let i = 0; i < len; i++) {
    const t = i / SR;
    const env =
      (t < attack ? t / attack : 1) *
      Math.exp((-t / durSec) * 4.2) *
      (1 - Math.pow(t / durSec, 6));
    const phase = 2 * Math.PI * freq * t;
    const body =
      Math.sin(phase) +
      warmth * Math.sin(phase * 2) * Math.exp(-t * 9) +
      warmth * 0.35 * Math.sin(phase * 3) * Math.exp(-t * 14);
    const s = body * env * amp;
    addStereo(start + i, s * panL, s * panR);
  }
}

// Warm sustained ambient pad note
function addPad(tSec, durSec, freq, amp, pan = 0) {
  const start = Math.floor(tSec * SR);
  const len = Math.floor(durSec * SR);
  const panL = Math.cos(((pan + 1) * Math.PI) / 4);
  const panR = Math.sin(((pan + 1) * Math.PI) / 4);
  const atk = Math.min(0.85, durSec * 0.3);
  const rel = Math.min(1.1, durSec * 0.35);
  for (let i = 0; i < len; i++) {
    const t = i / SR;
    let env = 1;
    if (t < atk) env = 0.5 - 0.5 * Math.cos((Math.PI * t) / atk);
    else if (t > durSec - rel) {
      const u = (durSec - t) / rel;
      env = 0.5 - 0.5 * Math.cos(Math.PI * Math.max(0, u));
    }
    const sL =
      (Math.sin(2 * Math.PI * freq * t) +
        0.18 * Math.sin(2 * Math.PI * (freq * 2) * t)) *
      env *
      amp *
      panL;
    const sR =
      (Math.sin(2 * Math.PI * (freq + 0.35) * t) +
        0.18 * Math.sin(2 * Math.PI * (freq * 2 - 0.25) * t)) *
      env *
      amp *
      panR;
    addStereo(start + i, sL, sR);
  }
}

// Soft muted pulse kick (never boomy)
function addSoftPulse(tSec, amp = 0.16) {
  const start = Math.floor(tSec * SR);
  const len = Math.floor(0.16 * SR);
  let phase = 0;
  for (let i = 0; i < len; i++) {
    const t = i / SR;
    const freq = 54 + 62 * Math.exp(-t * 36);
    phase += (2 * Math.PI * freq) / SR;
    const env = Math.min(1, t / 0.004) * Math.exp(-t * 22);
    const s = Math.sin(phase) * env * amp;
    addStereo(start + i, s, s);
  }
}

// Brushed minimalist hi-hat tick
function addSoftHat(tSec, amp = 0.032, pan = 0.12) {
  const start = Math.floor(tSec * SR);
  const len = Math.floor(0.045 * SR);
  const n = highpass(lowpassNoise(len, 9500), 5200);
  const panL = Math.cos(((pan + 1) * Math.PI) / 4);
  const panR = Math.sin(((pan + 1) * Math.PI) / 4);
  for (let i = 0; i < len; i++) {
    const t = i / SR;
    const env = Math.min(1, t / 0.002) * Math.exp(-t * 78);
    const s = n[i] * env * amp;
    addStereo(start + i, s * panL, s * panR);
  }
}

// === TACTILE UI FOLEY LIBRARY ===
function sfxClick(tSec, amp = 0.26, pitchMul = 1.0, pan = 0) {
  const start = Math.floor(tSec * SR);
  const len = Math.floor(0.035 * SR);
  const n = highpass(lowpassNoise(len, 5200 * pitchMul), 1400);
  const panL = Math.cos(((pan + 1) * Math.PI) / 4);
  const panR = Math.sin(((pan + 1) * Math.PI) / 4);
  let phase = 0;
  for (let i = 0; i < len; i++) {
    const t = i / SR;
    const envNoise = Math.exp(-t * 260);
    const f = (1650 * pitchMul) * Math.exp(-t * 60) + 420 * pitchMul;
    phase += (2 * Math.PI * f) / SR;
    const envBody = Math.exp(-t * 145);
    const s = (n[i] * envNoise * 1.15 + Math.sin(phase) * envBody * 0.42) * amp;
    addStereo(start + i, s * panL, s * panR);
  }
}

function sfxWhisperChime(tSec, amp = 0.14) {
  addTone(tSec, 0.28, 587.33, amp, -0.08, 0.12); // D5
  addTone(tSec + 0.085, 0.36, 880.0, amp * 0.9, 0.08, 0.12); // A5
}

function sfxFileDrop(tSec, amp = 0.28) {
  const start = Math.floor(tSec * SR);
  const len = Math.floor(0.11 * SR);
  const n = lowpassNoise(len, 1800);
  let phase = 0;
  for (let i = 0; i < len; i++) {
    const t = i / SR;
    const f = 155 * Math.exp(-t * 32) + 52;
    phase += (2 * Math.PI * f) / SR;
    const thud = Math.sin(phase) * Math.min(1, t / 0.003) * Math.exp(-t * 34);
    const air = n[i] * Math.exp(-t * 95) * 0.35;
    const s = (thud * 0.9 + air) * amp;
    addStereo(start + i, s, s);
  }
}

function sfxScrubAlert(tSec, amp = 0.15) {
  addTone(tSec, 0.12, 440.0, amp, -0.1, 0.15);
  addTone(tSec + 0.085, 0.16, 659.25, amp * 1.05, 0.1, 0.15);
}

function sfxPopupRise(tSec, amp = 0.14) {
  const start = Math.floor(tSec * SR);
  const len = Math.floor(0.13 * SR);
  let phase = 0;
  for (let i = 0; i < len; i++) {
    const t = i / SR;
    const u = t / 0.13;
    const f = 320 + 290 * (1 - Math.pow(1 - u, 3));
    phase += (2 * Math.PI * f) / SR;
    const env = Math.sin(Math.PI * u) * Math.exp(-t * 10);
    const s = Math.sin(phase) * env * amp;
    addStereo(start + i, s * 0.85, s);
  }
}

function sfxConfirmSnap(tSec, amp = 0.22) {
  sfxClick(tSec, amp * 1.1, 1.15, 0.05);
  addTone(tSec + 0.015, 0.24, 587.33, amp * 0.55, -0.05, 0.15);
  addTone(tSec + 0.065, 0.32, 880.0, amp * 0.5, 0.08, 0.12);
}

function sfxLock100Chord(tSec, amp = 0.16) {
  // Crisp major-9th lift (D3, A3, D4, F#4, A4, E5) — warm resolved completion
  sfxClick(tSec, 0.26, 0.95, 0);
  const notes = [
    [146.83, 2.2, 0.75, -0.18],
    [220.0, 2.1, 0.65, 0.16],
    [293.66, 2.0, 0.72, -0.1],
    [369.99, 1.9, 0.55, 0.12],
    [440.0, 1.85, 0.6, -0.08],
    [659.25, 1.7, 0.42, 0.2],
  ];
  notes.forEach(([freq, dur, rel, pan], idx) => {
    addTone(tSec + idx * 0.018, dur, freq, amp * rel, pan, 0.18);
  });
}

function sfxKeycapChord(tSec) {
  sfxClick(tSec, 0.22, 0.85, -0.15);
  sfxClick(tSec + 0.075, 0.24, 1.0, 0.0);
  sfxClick(tSec + 0.15, 0.28, 1.18, 0.15);
  addTone(tSec + 0.18, 0.38, 587.33, 0.1, 0, 0.12);
}

function sfxWhoosh(tSec, dur = 0.26, amp = 0.09) {
  const start = Math.floor(tSec * SR);
  const len = Math.floor(dur * SR);
  const n = highpass(lowpassNoise(len, 2200), 260);
  for (let i = 0; i < len; i++) {
    const u = i / len;
    const env = Math.sin(Math.PI * u) * Math.sin(Math.PI * u);
    const s = n[i] * env * amp;
    addStereo(start + i, s * (1 - 0.25 * u), s * (0.75 + 0.25 * u));
  }
}

// =========================================================================
// 1. MINIMAL MONOCHROME STUDIO BED (112 BPM = 0.535714s per beat)
// =========================================================================
const BEAT = 60 / 112;
const totalBeats = Math.floor(49.2 / BEAT);

// Ambient harmonic pads following the 7-scene emotional arc
// Dm9 -> Bbmaj7 -> C6 -> Dm9 -> Lift to Dmaj9 at 28.5s -> Calm Dm9 -> Resolve Dadd9
const padProg = [
  [0.0, 7.6, [146.83, 220.0, 329.63], 0.052], // S1: Dm(add9)
  [7.4, 7.3, [116.54, 220.0, 293.66], 0.052], // S2: Bbmaj7
  [14.4, 8.8, [130.81, 196.0, 293.66, 329.63], 0.056], // S3: C6/9
  [22.9, 5.8, [146.83, 220.0, 261.63, 329.63], 0.06], // S4 buildup: Dm9
  [28.5, 4.0, [146.83, 220.0, 369.99, 440.0], 0.072], // S4 100% LOCK: Dmaj lift!
  [32.1, 7.6, [146.83, 220.0, 329.63], 0.054], // S5: Output confident Dm9
  [39.5, 7.1, [116.54, 174.61, 293.66], 0.05], // S6: Settings warm Bb
  [46.5, 5.1, [146.83, 220.0, 293.66, 329.63], 0.054], // S7: Final resolve
];

for (const [start, dur, freqs, amp] of padProg) {
  freqs.forEach((f, idx) => {
    const pan = (idx % 2 === 0 ? -1 : 1) * 0.22;
    addPad(start, dur, f, amp / Math.sqrt(freqs.length), pan);
  });
}

// Gentle rhythmic pulse + minimalist arpeggio motif
const arpNotes = [293.66, 329.63, 440.0, 349.23, 293.66, 440.0, 523.25, 440.0];
const arpMajor = [293.66, 369.99, 440.0, 587.33, 440.0, 659.25, 587.33, 440.0];

for (let b = 0; b < totalBeats; b++) {
  const t = b * BEAT;
  // Hold breath slightly during 100% lock & final end card
  const isLockHold = t >= 28.4 && t <= 31.6;
  const isEndFade = t >= 48.8;

  if (!isLockHold && !isEndFade) {
    // Pulse kick on beat 0 and beat 2
    if (b % 2 === 0) {
      const kickAmp = t >= 14.4 && t < 46.5 ? 0.145 : 0.105;
      addSoftPulse(t, kickAmp);
    }
    // Minimal brushed off-beat tick once controls start flipping (S3–S6)
    if (t >= 14.4 && t < 46.5) {
      addSoftHat(t + BEAT * 0.5, 0.026, (b % 2 === 0 ? 1 : -1) * 0.18);
    }
    // Delicate sparse pluck on eighth-note grid
    if (b % 2 === 0 || (t >= 14.4 && t < 28.3)) {
      const seq = t >= 28.4 && t < 32.0 ? arpMajor : arpNotes;
      const note = seq[b % seq.length];
      addTone(
        t,
        0.34,
        note,
        t >= 14.4 && t < 28.4 ? 0.044 : 0.032,
        ((b % 4) - 1.5) * 0.16,
        0.2
      );
    }
  }
}

// =========================================================================
// 2. EXACT TIMELINE-SYNCED UI FOLEY & SCENE TRANSITION CUES
// =========================================================================

// Scene 01 (0.0s - 7.5s): Whisper, Speech Repair, Precision Upgrade
sfxWhisperChime(0.22, 0.13);
sfxClick(1.9, 0.24, 1.1, 0); // AUTO-REPAIR SPEECH triggers
sfxClick(3.8, 0.25, 1.0, -0.05); // Cursor clicks dotted "snappy"
sfxConfirmSnap(4.7, 0.22); // Upgrades "snappy" -> 74/100
sfxWhoosh(7.35, 0.24, 0.065);

// Scene 02 (7.5s - 14.5s): Drag .log, Drop, Secret Scrubber, Linter Resolve
sfxClick(8.2, 0.18, 0.9, -0.15); // Pick up file
sfxFileDrop(9.1, 0.28); // Drop ue5_parry_crash.log
sfxScrubAlert(9.75, 0.15); // [!] SECRET SCRUBBER ARMED
sfxClick(12.6, 0.24, 1.08, 0.1); // Click RESOLVE
sfxConfirmSnap(12.75, 0.18); // LINT: 0 CONTRADICTIONS
sfxWhoosh(14.35, 0.24, 0.065);

// Scene 03 (14.5s - 23.0s): Controls Bar & Game Brief 01C
sfxClick(15.2, 0.24, 1.0, -0.2); // DEPTH: 05
sfxClick(16.25, 0.22, 1.08, -0.08); // AI cycle 1
sfxClick(16.75, 0.22, 1.12, -0.08); // AI cycle 2
sfxClick(17.25, 0.24, 1.18, -0.08); // Lock AI: CLAUDE (XML)
sfxClick(18.15, 0.24, 1.02, 0.08); // ENGINE: BOSS_RUSH_UE5
sfxClick(18.75, 0.2, 1.14, 0.16); // WEB RESEARCH checked
sfxClick(19.3, 0.26, 0.96, 0.22); // Open GAME BRIEF
sfxClick(20.15, 0.19, 1.15, -0.15); // Toggle pill 1
sfxClick(20.6, 0.19, 1.2, 0.0); // Toggle pill 2
sfxClick(21.05, 0.19, 1.25, 0.15); // Toggle pill 3
sfxClick(22.15, 0.3, 0.88, -0.1); // Press FORGE PROMPT ->
sfxConfirmSnap(22.3, 0.2);
sfxWhoosh(22.85, 0.24, 0.07);

// Scene 04 (23.0s - 32.0s): 6-Pillar Quality Scale -> 100% PERFECT
sfxPopupRise(24.5, 0.15); // Popup #1 rises
sfxConfirmSnap(25.95, 0.24); // Click YES, ADD -> 84%
sfxPopupRise(26.75, 0.15); // Popup #2 rises
sfxConfirmSnap(28.15, 0.25); // Click YES, ADD
sfxLock100Chord(28.45, 0.18); // 100% PERFECT PROMPT LOCK!
sfxWhoosh(31.85, 0.24, 0.065);

// Scene 05 (32.0s - 39.5s): Forged Output, Skills & FIX AI OUTPUT
sfxClick(33.4, 0.2, 1.1, -0.1); // Format tab highlight
sfxClick(35.4, 0.26, 0.96, 0.15); // Click FIX AI OUTPUT
sfxPopupRise(35.5, 0.12); // Correction drawer opens
sfxConfirmSnap(37.6, 0.2); // Delta ready highlight
sfxWhoosh(39.35, 0.24, 0.065);

// Scene 06 (39.5s - 46.5s): Settings 06 // Configuration
sfxClick(40.7, 0.22, 1.05, -0.18); // Toggle GPU Metal/CUDA
sfxClick(42.2, 0.22, 1.12, 0.0); // Highlight Adaptive Memory
sfxClick(43.6, 0.22, 1.16, 0.18); // Voice Macro toggle
sfxConfirmSnap(45.0, 0.24); // Click SAVE SETTINGS
sfxWhoosh(46.35, 0.24, 0.065);

// Scene 07 (46.5s - 52.0s): Ctrl+Shift+Space Mini-HUD -> Final Lockup
sfxKeycapChord(46.65); // CTRL + SHIFT + SPACE
sfxWhoosh(48.55, 0.3, 0.08); // Condense to wordmark
sfxLock100Chord(49.2, 0.14); // Final clean warm resolve chord

// =========================================================================
// 3. SHARED ROOM TAIL (subtle stereo studio reverb) + SOFT LIMITER + FADES
// =========================================================================
const d1 = Math.floor(0.031 * SR);
const d2 = Math.floor(0.053 * SR);
const d3 = Math.floor(0.089 * SR);
const wetL = new Float32Array(NUM_SAMPLES);
const wetR = new Float32Array(NUM_SAMPLES);

for (let i = 0; i < NUM_SAMPLES; i++) {
  let rl = 0;
  let rr = 0;
  if (i >= d1) {
    rl += L[i - d1] * 0.14;
    rr += R[i - d1] * 0.12;
  }
  if (i >= d2) {
    rl += R[i - d2] * 0.1;
    rr += L[i - d2] * 0.11;
  }
  if (i >= d3) {
    rl += (L[i - d3] + wetL[i - d3] * 0.35) * 0.08;
    rr += (R[i - d3] + wetR[i - d3] * 0.35) * 0.08;
  }
  wetL[i] = rl;
  wetR[i] = rr;
}

// Mix dry + room, apply gentle fade-in (0.08s) and fade-out (0.9s) and soft saturation
const fadeIn = Math.floor(0.08 * SR);
const fadeOut = Math.floor(0.95 * SR);
let maxPeak = 0;
for (let i = 0; i < NUM_SAMPLES; i++) {
  let g = 1.0;
  if (i < fadeIn) g = i / fadeIn;
  else if (i > NUM_SAMPLES - fadeOut) {
    const u = (NUM_SAMPLES - i) / fadeOut;
    g = 0.5 - 0.5 * Math.cos(Math.PI * Math.max(0, u));
  }
  const sl = Math.tanh((L[i] + wetL[i]) * 1.15) * g;
  const sr = Math.tanh((R[i] + wetR[i]) * 1.15) * g;
  L[i] = sl;
  R[i] = sr;
  const p = Math.max(Math.abs(sl), Math.abs(sr));
  if (p > maxPeak) maxPeak = p;
}

// Write 16-bit PCM WAV
const targetPeak = 0.85;
const norm = maxPeak > 0 ? targetPeak / maxPeak : 1;
const dataSize = NUM_SAMPLES * 2 * 2;
const buf = Buffer.alloc(44 + dataSize);
buf.write("RIFF", 0);
buf.writeUInt32LE(36 + dataSize, 4);
buf.write("WAVE", 8);
buf.write("fmt ", 12);
buf.writeUInt32LE(16, 16);
buf.writeUInt16LE(1, 20); // PCM
buf.writeUInt16LE(2, 22); // Stereo
buf.writeUInt32LE(SR, 24);
buf.writeUInt32LE(SR * 4, 28);
buf.writeUInt16LE(4, 32);
buf.writeUInt16LE(16, 34);
buf.write("data", 36);
buf.writeUInt32LE(dataSize, 40);

let off = 44;
for (let i = 0; i < NUM_SAMPLES; i++) {
  const il = Math.max(-32767, Math.min(32767, Math.round(L[i] * norm * 32767)));
  const ir = Math.max(-32767, Math.min(32767, Math.round(R[i] * norm * 32767)));
  buf.writeInt16LE(il, off);
  buf.writeInt16LE(ir, off + 2);
  off += 4;
}

const outPath = path.resolve("assets/audio/soundtrack-raw.wav");
fs.mkdirSync(path.dirname(outPath), { recursive: true });
fs.writeFileSync(outPath, buf);
console.log(
  `Wrote ${outPath} (${DURATION}s, ${SR}Hz stereo, pre-norm peak=${maxPeak.toFixed(3)})`
);
