use std::collections::HashSet;

use crate::models::{DictionaryMatch, EngineProfile};
use crate::phonetic;

pub struct DictEntry {
    pub id: &'static str,
    pub canonical: &'static str,
    pub prompt_phrase: &'static str,
    pub definition: &'static str,
    pub domain: &'static str, // matches DomainPack ids or "general"
    pub triggers: &'static [&'static str],
    pub companions: &'static [&'static str],
}

macro_rules! entry {
    ($id:expr, $canonical:expr, $phrase:expr, $def:expr, $domain:expr, [$($trig:expr),+ $(,)?], [$($comp:expr),* $(,)?]) => {
        DictEntry {
            id: $id,
            canonical: $canonical,
            prompt_phrase: $phrase,
            definition: $def,
            domain: $domain,
            triggers: &[$($trig),+],
            companions: &[$($comp),*],
        }
    };
}

pub static DICTIONARY_ENTRIES: &[DictEntry] = &[
    // =========================================================================
    // 1. LIGHTING & 3D GRAPHICS
    // =========================================================================
    entry!(
        "global_illumination",
        "Global Illumination (GI)",
        "real-time Global Illumination (GI) with multi-bounce indirect diffuse lighting and irradiance probes",
        "Simulates light bouncing off surfaces onto nearby geometry for natural ambient fill and color bleed.",
        "graphics_shaders",
        ["global illumination", "global elimination", "bounced light", "bounce light", "indirect light", "indirect lighting", "light bounce", "good lighting", "game lighting", "lighting", "lumen", "ddgi", "radiosity", "gi"],
        ["ambient_occlusion", "aces_tonemapping", "cascaded_shadows"]
    ),
    entry!(
        "ambient_occlusion",
        "Ambient Occlusion (SSAO / GTAO)",
        "Ground-Truth Ambient Occlusion (GTAO / SSAO) grounding contact crevices without dark haloing",
        "Darkens tight corners, creases, and contact points where ambient light is occluded.",
        "graphics_shaders",
        ["ambient occlusion", "ssao", "gtao", "hbao", "contact shadows", "crevice shadow", "dark corners"],
        ["global_illumination", "pbr_materials"]
    ),
    entry!(
        "cascaded_shadows",
        "Cascaded Shadow Maps (CSM)",
        "Cascaded Shadow Maps (CSM) with logarithmic splits, world-space texel snapping, and PCF/PCSS filtering",
        "Splits the camera frustum into distance cascades so near shadows stay crisp without wasting resolution.",
        "graphics_shaders",
        ["shadow cascade", "shadow cascades", "cascaded shadow", "csm", "crisp shadows", "shadow shimmer", "sun shadows", "directional shadow"],
        ["texel_snapping", "depth_prepass"]
    ),
    entry!(
        "ray_tracing",
        "Hardware Ray Tracing / Path Tracing",
        "BVH-accelerated ray tracing with hybrid screen-space fallback and spatiotemporal denoising (ReSTIR / SVGF)",
        "Traces physical light rays against acceleration structures for accurate reflections, shadows, and GI.",
        "graphics_shaders",
        ["ray tracing", "raytracing", "path tracing", "rtx", "restir", "svgf", "ray traced", "denoiser"],
        ["bvh_spatial", "global_illumination"]
    ),
    entry!(
        "pbr_materials",
        "Physically Based Rendering (PBR)",
        "energy-conserving metallic/roughness PBR using Cook-Torrance GGX microfacet BRDF",
        "Ensures materials respond realistically to any lighting environment via physical reflectance parameters.",
        "graphics_shaders",
        ["pbr", "physically based", "ggx", "brdf", "metallic roughness", "realistic materials", "albedo", "fresnel"],
        ["global_illumination", "aces_tonemapping"]
    ),
    entry!(
        "subsurface_scattering",
        "Subsurface Scattering (SSS)",
        "separable screen-space Subsurface Scattering (SSS) for translucent skin, foliage, and wax",
        "Simulates light penetrating translucent surfaces and scattering beneath before exiting.",
        "graphics_shaders",
        ["subsurface", "sss", "skin shader", "translucent skin", "foliage light", "backlit leaf"],
        ["pbr_materials"]
    ),
    entry!(
        "volumetric_fog",
        "Volumetric Fog & God Rays",
        "froxel-based volumetric fog with anisotropic Mie phase scattering and temporal reprojection",
        "Renders 3D atmospheric shafts of light, mist, and depth-based aerial perspective.",
        "graphics_shaders",
        ["volumetric fog", "god rays", "light shafts", "atmosphere", "froxel", "fog", "mist", "haze"],
        ["global_illumination", "aces_tonemapping"]
    ),
    entry!(
        "ssr_reflections",
        "Screen-Space Reflections (SSR)",
        "stochastic Hi-Z Screen-Space Reflections (SSR) with roughness-based cone tracing and probe fallback",
        "Reflects on-screen geometry off glossy floors, puddles, and metal surfaces at low GPU cost.",
        "graphics_shaders",
        ["screen space reflection", "ssr", "water reflection", "puddle reflection", "glossy floor", "mirror surface"],
        ["hiz_culling", "pbr_materials"]
    ),
    entry!(
        "taa_upscaling",
        "Temporal Anti-Aliasing (TAA / FSR / DLSS)",
        "jittered Temporal Anti-Aliasing (TAA) with YCoCg variance clamping and motion-vector disocclusion rejection",
        "Smooths jagged sub-pixel edges across frames using velocity buffers without excessive blur or ghosting.",
        "graphics_shaders",
        ["taa", "anti aliasing", "antialiasing", "dlss", "fsr", "upscaling", "jagged edges", "ghosting", "shimmering"],
        ["motion_vectors", "aces_tonemapping"]
    ),
    entry!(
        "aces_tonemapping",
        "ACES Filmic Tone Mapping",
        "ACES Filmic HDR-to-LDR tone mapping curve with auto-exposure luminance histogram adaptation",
        "Prevents bright highlights from clipping harshly and delivers cinematic color saturation.",
        "graphics_shaders",
        ["tone mapping", "tonemap", "aces", "hdr", "exposure", "blown out highlights", "cinematic color", "color grading"],
        ["bloom_postprocess", "global_illumination"]
    ),
    entry!(
        "clustered_deferred",
        "Deferred / Forward+ Clustered Shading",
        "tiled/clustered light culling supporting hundreds of dynamic point and spot lights with zero overdraw",
        "Organizes lights into 3D frustum clusters so scenes scale cleanly to many dynamic light sources.",
        "graphics_shaders",
        ["deferred", "forward plus", "clustered lighting", "many lights", "dynamic lights", "gbuffer", "g-buffer"],
        ["depth_prepass", "async_compute"]
    ),
    entry!(
        "parallax_occlusion",
        "Parallax Occlusion Mapping (POM)",
        "ray-marched Parallax Occlusion Mapping (POM) with silhouette self-shadowing",
        "Adds deep 3D surface relief to brick, cobblestone, and terrain textures without extra polygons.",
        "graphics_shaders",
        ["parallax", "pom", "height map", "depth texture", "brick depth", "relief mapping"],
        ["pbr_materials", "mipmap_aniso"]
    ),
    entry!(
        "normal_roughness_maps",
        "Normal & Roughness Detail Maps",
        "BC5 tangent-space normal maps and linear roughness/AO packed channel textures",
        "Encodes fine micro-surface bumps and specular variation efficiently in GPU memory.",
        "graphics_shaders",
        ["normal map", "bump map", "roughness map", "orm texture", "micro detail", "tangent space"],
        ["pbr_materials", "mipmap_aniso"]
    ),
    entry!(
        "hiz_culling",
        "Hi-Z GPU Occlusion Culling",
        "hierarchical-Z (Hi-Z) GPU-driven occlusion culling feeding Multi-Draw Indirect buffers",
        "Skips drawing hidden meshes behind walls/hills entirely on the GPU.",
        "graphics_shaders",
        ["occlusion culling", "hi-z", "hiz", "gpu culling", "draw indirect", "hidden geometry", "overdraw"],
        ["frustum_culling", "lod_nanite"]
    ),
    entry!(
        "frustum_culling",
        "SIMD Frustum Culling",
        "AABB/sphere SIMD camera-frustum culling before draw submission",
        "Drops off-screen geometry immediately on CPU or compute shaders before rasterization.",
        "graphics_shaders",
        ["frustum culling", "offscreen culling", "view frustum", "cull objects"],
        ["hiz_culling", "draw_batching"]
    ),
    entry!(
        "lod_nanite",
        "Level of Detail (LOD / Meshlets)",
        "smooth cross-faded LOD transitions or cluster/meshlet DAG streaming (Nanite-style)",
        "Reduces triangle density smoothly at distance while eliminating jarring LOD popping.",
        "graphics_shaders",
        ["lod", "level of detail", "nanite", "meshlet", "poly count", "lod popping", "triangle budget"],
        ["hiz_culling", "asset_streaming"]
    ),
    entry!(
        "async_compute",
        "Async Compute Pipeline",
        "overlapped Async Compute queues with explicit UAV barriers and minimal GPU fence stalls",
        "Runs compute work (culling, AO, particles) concurrently alongside main graphics passes.",
        "graphics_shaders",
        ["async compute", "compute shader", "compute pass", "uav barrier", "gpu overlap", "dx12 compute", "vulkan compute"],
        ["render_graph", "frame_pacing_budget"]
    ),
    entry!(
        "render_graph",
        "RenderGraph / FrameGraph",
        "declarative RenderGraph / FrameGraph automating transient texture aliasing and resource barriers",
        "Manages GPU pass dependencies, memory reuse, and barrier synchronization automatically.",
        "graphics_shaders",
        ["render graph", "frame graph", "rdg", "render pass", "barrier", "transient resource"],
        ["async_compute", "depth_prepass"]
    ),
    entry!(
        "shader_hlsl_glsl",
        "Custom Shaders (HLSL / GLSL / WGSL)",
        "branch-minimized HLSL/GLSL/WGSL shaders avoiding divergent texture reads and register pressure",
        "Writes high-occupancy GPU programs across DX12, Vulkan, OpenGL, or WebGPU.",
        "graphics_shaders",
        ["shader", "hlsl", "glsl", "wgsl", "pixel shader", "vertex shader", "shader code", "material shader"],
        ["render_graph", "pbr_materials"]
    ),
    entry!(
        "draw_batching",
        "GPU Instancing & Draw Batching",
        "instanced rendering and SRP/static draw-call batching for high object density",
        "Merges thousands of identical foliage, props, or debris into single GPU draw calls.",
        "graphics_shaders",
        ["draw calls", "instancing", "batching", "gpu instancing", "foliage", "too many draw calls"],
        ["frustum_culling", "hiz_culling"]
    ),
    entry!(
        "sdf_fields",
        "Signed Distance Fields (SDF)",
        "analytical and voxel Signed Distance Fields (SDF) for soft shadows, decals, and UI shapes",
        "Represents distance to nearest surface for clean raymarching, collision, and sharp vector rendering.",
        "graphics_shaders",
        ["sdf", "signed distance", "distance field", "raymarch", "ray marching"],
        ["global_illumination", "shader_hlsl_glsl"]
    ),
    entry!(
        "bloom_postprocess",
        "Dual-Filter Bloom & Post-Processing",
        "energy-conserving dual-Kawase HDR bloom with threshold knee and vignette/chromatic controls",
        "Adds natural optical glow around bright light sources without washing out midtones.",
        "graphics_shaders",
        ["bloom", "glow", "post process", "post processing", "postprocess", "lens flare"],
        ["aces_tonemapping", "volumetric_fog"]
    ),
    entry!(
        "depth_prepass",
        "Early Depth Pre-Pass",
        "Z-only depth pre-pass maximizing Early-Z rejection in heavy pixel shader passes",
        "Populates the depth buffer cheaply first so expensive lighting shaders never shade hidden pixels.",
        "graphics_shaders",
        ["depth prepass", "z prepass", "early z", "depth buffer", "overdraw"],
        ["clustered_deferred", "render_graph"]
    ),
    entry!(
        "mipmap_aniso",
        "Mipmapping & Anisotropic Filtering",
        "trilinear mipmap streaming with 8x–16x anisotropic filtering at grazing angles",
        "Prevents texture aliasing shimmer in the distance and keeps floors sharp at oblique views.",
        "graphics_shaders",
        ["mipmap", "anisotropic", "blurry floor", "texture shimmer", "texture filtering"],
        ["taa_upscaling", "normal_roughness_maps"]
    ),
    entry!(
        "texel_snapping",
        "World-Space Texel Grid Snapping",
        "quantized shadow-frustum projection snapped to world-space texel increments",
        "Eliminates crawling edge shimmer on shadows whenever the camera pans or rotates.",
        "graphics_shaders",
        ["texel snapping", "shadow shimmer", "crawling shadows", "pixel swimming"],
        ["cascaded_shadows", "taa_upscaling"]
    ),
    entry!(
        "motion_vectors",
        "Per-Pixel Motion Vectors",
        "screen-space velocity/motion vector pass covering camera + skinned skeletal movement",
        "Feeds temporal upscalers, TAA, and shutter motion blur accurately for moving characters.",
        "graphics_shaders",
        ["motion vector", "velocity buffer", "motion blur", "shutter blur", "disocclusion"],
        ["taa_upscaling"]
    ),
    entry!(
        "frame_pacing_budget",
        "Strict Frame Pacing & GPU Budget",
        "bounded millisecond frame budget (16.67 ms @ 60 Hz / 8.33 ms @ 120 Hz) eliminating CPU-GPU stalls",
        "Targets consistent frame delivery times rather than erratic average FPS.",
        "graphics_shaders",
        ["frame pacing", "60 fps", "120 fps", "fps drops", "stutter", "frame time", "hitching", "smooth fps"],
        ["async_compute", "flamegraph_profiling"]
    ),

    // =========================================================================
    // 2. GAME DESIGN, COMBAT & GAME FEEL
    // =========================================================================
    entry!(
        "input_buffering",
        "Input Buffering Queue",
        "100–180 ms circular input buffer capturing attack, dodge, and parry inputs during recovery",
        "Remembers button presses made slightly early so combat chains and jumps feel effortlessly responsive.",
        "game_combat",
        ["input buffer", "input buffering", "early button press", "dropped inputs", "queued attack", "responsive controls"],
        ["animation_cancel", "coyote_time", "parry_posture"]
    ),
    entry!(
        "hitstop",
        "Hitstop (Freeze-Frame Juice)",
        "curve-driven hitstop freeze frames paired with additive hit-flash and directional micro camera shake",
        "Briefly pauses attacker/defender impact frames on heavy hits to convey visceral weight.",
        "game_combat",
        ["hitstop", "hit stop", "freeze frame", "impact pause", "melee weight", "punchy combat", "juice"],
        ["camera_shake_fov", "parry_posture", "swept_hitbox"]
    ),
    entry!(
        "coyote_time",
        "Coyote Time & Ledge Grace",
        "80–120 ms coyote-time ledge forgiveness window after walking off geometry",
        "Lets players still jump for a fraction of a second after stepping off a ledge so platforming feels fair.",
        "game_combat",
        ["coyote time", "ledge jump", "platforming feel", "missed jump", "edge grace"],
        ["jump_buffering", "character_capsule"]
    ),
    entry!(
        "jump_buffering",
        "Jump Buffering & Variable Jump Height",
        "pre-landing jump buffer with apex gravity hang-time and early-release jump cut",
        "Makes jumping responsive on landing and lets players control arc height precisely.",
        "game_combat",
        ["jump buffer", "variable jump", "jump feel", "apex gravity", "platformer jump"],
        ["coyote_time", "input_buffering"]
    ),
    entry!(
        "animation_cancel",
        "Animation Cancel Windows",
        "data-driven EarlyCancel and RecoveryCancel notify windows gating dodge/parry interrupts",
        "Lets skilled players cancel recovery frames into defensive moves at precise animation phases.",
        "game_combat",
        ["cancel window", "animation cancel", "dodge cancel", "feint", "recovery cancel", "tight combat"],
        ["input_buffering", "combat_fsm"]
    ),
    entry!(
        "parry_posture",
        "Parry & Posture System",
        "frame-exact parry deflection windows (Startup / Active / Recovery) with posture damage and riposte state",
        "Rewards timed blocks with stagger, posture breaks, and counter-attack openings.",
        "game_combat",
        ["parry", "parrying", "deflect", "deflection", "posture", "sekiro", "riposte", "perfect block", "guard break"],
        ["input_buffering", "hitstop", "telegraphed_windup"]
    ),
    entry!(
        "iframes",
        "Invulnerability Frames (i-Frames)",
        "authoritative dodge i-frame intervals decoupled from visual trail VFX",
        "Grants brief damage immunity during dodge/roll animations with clear hurtbox state transitions.",
        "game_combat",
        ["iframe", "iframes", "i-frames", "dodge roll", "invincible dodge", "invulnerability"],
        ["swept_hitbox", "combat_fsm"]
    ),
    entry!(
        "swept_hitbox",
        "Swept Hitbox / Hurtbox Collision",
        "sub-stepped capsule/ribbon swept hitbox-vs-hurtbox collision preventing fast-swing tunneling",
        "Sweeps weapon arcs between frames so fast swings never pass through enemies missed.",
        "game_combat",
        ["hitbox", "hurtbox", "sword collision", "weapon swing", "hit detection", "missed swing", "melee collision"],
        ["hitstop", "fixed_timestep"]
    ),
    entry!(
        "root_motion",
        "Root Motion & Motion Matching",
        "velocity-warped root motion or pose-database motion matching with responsive turn-in-place",
        "Eliminates foot-sliding by driving character translation directly from authored locomotion arcs.",
        "game_combat",
        ["root motion", "motion matching", "foot sliding", "locomotion animation", "stride"],
        ["inverse_kinematics", "combat_fsm"]
    ),
    entry!(
        "inverse_kinematics",
        "Inverse Kinematics (IK)",
        "two-bone limb & foot-placement IK adapting dynamically to slopes, stairs, and weapon grips",
        "Keeps feet planted on uneven terrain and hands aligned on shields, rails, or weapons.",
        "game_combat",
        ["ik", "inverse kinematics", "foot placement", "stairs feet", "hand alignment", "aim ik"],
        ["root_motion", "ragdoll_blend"]
    ),
    entry!(
        "ragdoll_blend",
        "Physical Animation & Ragdoll Blending",
        "active physical-animation hit reactions blending smoothly into full ragdoll on death",
        "Adds dynamic impact flinches while alive and natural collapses upon defeat.",
        "game_combat",
        ["ragdoll", "physical animation", "knockout physics", "hit reaction physics"],
        ["inverse_kinematics", "hitstop"]
    ),
    entry!(
        "spring_arm_camera",
        "Critically Damped Spring-Arm Camera",
        "critically damped spring-arm camera with collision whisker pull-in and look-ahead framing",
        "Tracks fast player movement smoothly without bouncy overshoot or clipping into walls.",
        "game_combat",
        ["camera follow", "spring arm", "third person camera", "camera clipping", "smooth camera", "lock on camera"],
        ["camera_shake_fov", "hitstop"]
    ),
    entry!(
        "camera_shake_fov",
        "Perlin Camera Trauma & Dynamic FOV",
        "decaying trauma-squared Perlin camera shake paired with velocity/parry dynamic FOV kicks",
        "Communicates speed, explosions, and heavy impacts clearly without inducing motion sickness.",
        "game_combat",
        ["camera shake", "screen shake", "fov kick", "dynamic fov", "trauma"],
        ["hitstop", "spring_arm_camera"]
    ),
    entry!(
        "combat_fsm",
        "Combat State Machine (FSM / HFSM)",
        "hierarchical combat state machine (HFSM) with explicit entry guards, interrupt priority, and state exit cleanup",
        "Prevents stuck animations or overlapping attack/dodge bugs through deterministic state transitions.",
        "game_combat",
        ["state machine", "fsm", "hfsm", "combat state", "stuck animation", "action state", "combat system"],
        ["input_buffering", "animation_cancel", "gas_abilities"]
    ),
    entry!(
        "gas_abilities",
        "Gameplay Ability System (GAS)",
        "data-driven Gameplay Ability System with GameplayTags, AttributeSets, cooldowns, and predicted effects",
        "Modularizes skills, buffs, status effects, and resource costs using composable tag rules.",
        "game_combat",
        ["ability system", "gas", "gameplay tags", "abilities", "cooldowns", "status effects", "buffs", "skills system"],
        ["combat_fsm", "client_prediction"]
    ),
    entry!(
        "telegraphed_windup",
        "Telegraphed Enemy Windups",
        "distinct audio-visual anticipation silhouettes + glint cues before active parryable attack frames",
        "Gives players fair, readable visual/sound cues to react with dodges or parries.",
        "game_combat",
        ["telegraph", "windup", "enemy telegraph", "unreadable attack", "parry flash", "glint"],
        ["parry_posture", "attack_tokens"]
    ),
    entry!(
        "combo_graph",
        "Branching Combo & Stance Graph",
        "DAG-structured light/heavy/directional combo branching with cancel-window link rules",
        "Supports responsive combo chains, stance switches, and directional finishers.",
        "game_combat",
        ["combo", "combos", "combo tree", "stance switch", "chain attacks"],
        ["input_buffering", "combat_fsm"]
    ),
    entry!(
        "pcg_generation",
        "Procedural Level Generation (PCG)",
        "seed-deterministic Wave Function Collapse / dungeon graph generation with critical-path validation",
        "Generates varied levels/biomes procedurally while guaranteeing playability and no dead ends.",
        "game_combat",
        ["procedural", "pcg", "random level", "dungeon generation", "wfc", "seed generation"],
        ["navmesh", "seeded_tests"]
    ),
    entry!(
        "ai_director",
        "Dynamic AI Director & Pacing",
        "intensity-curve AI Director throttling encounter spawns, ammo drops, and breather intervals",
        "Balances tension peaks and recovery troughs dynamically based on player performance.",
        "game_combat",
        ["ai director", "pacing", "wave spawner", "difficulty curve", "dynamic difficulty"],
        ["attack_tokens", "utility_ai"]
    ),
    entry!(
        "loot_rng",
        "Weighted Loot Table & Pity RNG",
        "seed-reproducible weighted loot tables with duplicate protection and bad-luck pity curves",
        "Ensures item drops feel rewarding and verifiable without extreme dry streaks.",
        "game_combat",
        ["loot", "drop table", "rng", "gacha", "treasure", "loot drops"],
        ["zero_copy_serialize", "seeded_tests"]
    ),
    entry!(
        "inventory_system",
        "Inventory, Grid & Equipment Model",
        "transactional inventory container separating item definitions from instance stacks and equip slots",
        "Prevents item duplication or loss bugs during dragging, stacking, crafting, and saving.",
        "game_combat",
        ["inventory", "backpack", "equipment slots", "item stack", "stash", "hotbar"],
        ["save_versioning", "deep_seams"]
    ),
    entry!(
        "quest_dialogue",
        "Quest & Dialogue State Graph",
        "fact-blackboard quest & branching dialogue graph with idempotent condition evaluation",
        "Tracks multi-step objectives, NPC memory flags, and safe save/load mid-quest.",
        "game_combat",
        ["quest", "dialogue", "branching story", "npc conversation", "quest log", "objectives"],
        ["blackboard", "save_versioning"]
    ),
    entry!(
        "haptics_rumble",
        "Haptic & Controller Rumble Curves",
        "envelope-shaped dual-motor / adaptive-trigger haptic cues synced to parry & weapon weight",
        "Reinforces physical combat hits and surface textures directly through controller feedback.",
        "game_combat",
        ["haptic", "haptics", "rumble", "controller vibration", "dual sense", "trigger resistance"],
        ["hitstop", "parry_posture"]
    ),
    entry!(
        "stealth_detection",
        "Stealth Light & Sound Detection",
        "ambient light-meter sampling + acoustic propagation cones with suspicious/alerted AI states",
        "Creates fair stealth detection curves with clear player feedback before combat triggers.",
        "game_combat",
        ["stealth", "sneak", "visibility", "detection meter", "suspicion"],
        ["perception_system", "behavior_tree"]
    ),
    entry!(
        "stamina_economy",
        "Stamina & Posture Resource Economy",
        "recovery-delayed stamina/posture pools preventing infinite dodge/block spam",
        "Creates tactical combat cadence between aggression, defense, and vulnerability.",
        "game_combat",
        ["stamina", "mana", "energy bar", "posture bar", "resource cost", "exhaustion"],
        ["parry_posture", "combat_fsm"]
    ),

    // =========================================================================
    // 3. GAME AI & NAVIGATION (Notice context-sensitive "tree" -> Behavior Tree!)
    // =========================================================================
    entry!(
        "behavior_tree",
        "Behavior Tree (BT)",
        "reactive Behavior Tree (BT) with decorator abort conditions, selectors, and Blackboard keys",
        "Structures modular AI decision hierarchies cleanly with reactive interrupts.",
        "game_combat",
        ["behavior tree", "behaviour tree", "ai tree", "tree", "decision tree", "enemy logic", "bt node"],
        ["blackboard", "navmesh", "attack_tokens"]
    ),
    entry!(
        "goap_ai",
        "Goal-Oriented Action Planning (GOAP)",
        "A*-planned GOAP action chains dynamically selecting tactics from precondition/effect world states",
        "Enables emergent, adaptable enemy behavior without hand-wiring every state transition.",
        "game_combat",
        ["goap", "goal oriented", "ai planner", "emergent ai", "smart enemy", "tactical ai"],
        ["blackboard", "utility_ai"]
    ),
    entry!(
        "utility_ai",
        "Utility AI Scoring",
        "normalized response-curve Utility AI evaluating weighted considerations with hysteresis",
        "Prevents AI flip-flopping by scoring competing actions smoothly along continuous curves.",
        "game_combat",
        ["utility ai", "response curve", "weighted ai", "ai scoring", "ai decision"],
        ["goap_ai", "attack_tokens"]
    ),
    entry!(
        "navmesh",
        "Navigation Mesh (NavMesh)",
        "Recast/Detour-style tiled NavMesh with dynamic nav-link jumps and runtime obstacle carving",
        "Gives AI characters clean walkable polygon surfaces, climb links, and door awareness.",
        "game_combat",
        ["navmesh", "navigation mesh", "pathfinding", "enemy stuck", "walkable area", "obstacle avoidance"],
        ["steering_rvo", "behavior_tree"]
    ),
    entry!(
        "flow_field",
        "A* / Flow-Field Crowd Pathfinding",
        "hierarchical HPA* or shared vector Flow-Field pathfinding for hundreds of units",
        "Scales horde/RTS unit pathfinding cleanly without per-unit A* CPU spikes.",
        "game_combat",
        ["flow field", "a*", "astar", "crowd pathfinding", "horde", "rts movement", "swarm movement"],
        ["navmesh", "steering_rvo"]
    ),
    entry!(
        "steering_rvo",
        "Steering & Local Avoidance (RVO / ORCA)",
        "velocity-obstacle RVO/ORCA crowd avoidance with separation and arrival damping",
        "Stops groups of enemies or NPCs from clumping or walking through one another.",
        "game_combat",
        ["rvo", "orca", "avoidance", "clumping", "crowd", "flocking", "steering"],
        ["navmesh", "attack_tokens"]
    ),
    entry!(
        "attack_tokens",
        "Attack-Token Coordinator",
        "slot/token-budgeted Enemy Combat Coordinator capping simultaneous aggressive attackers",
        "Ensures enemies flank, circle, and attack in fair readable rhythms rather than dogpiling at once.",
        "game_combat",
        ["attack token", "attack tokens", "dogpile", "surround player", "group combat", "squad attack"],
        ["telegraphed_windup", "behavior_tree"]
    ),
    entry!(
        "perception_system",
        "AI Sight & Hearing Perception",
        "async line-of-sight vision cones + noise-radius stimulus events with awareness decay",
        "Separates sensory input gathering from AI decision trees for believable stealth & alert behavior.",
        "game_combat",
        ["sight cone", "vision cone", "hearing", "ai senses", "line of sight", "awareness"],
        ["stealth_detection", "blackboard"]
    ),
    entry!(
        "blackboard",
        "AI Blackboard Memory",
        "typed key-value Blackboard sharing target transforms, last-known positions, and threat scores",
        "Decouples perception sensors from Behavior Tree or GOAP execution nodes.",
        "game_combat",
        ["blackboard", "ai memory", "last known position", "shared ai state"],
        ["behavior_tree", "perception_system"]
    ),

    // =========================================================================
    // 4. PHYSICS & SPATIAL DATA STRUCTURES
    // =========================================================================
    entry!(
        "fixed_timestep",
        "Fixed-Timestep Simulation Loop",
        "fixed-delta physics/combat accumulator loop with render-transform interpolation",
        "Guarantees identical deterministic physics & combat frames regardless of 30/60/144+ Hz FPS.",
        "engine_systems",
        ["fixed timestep", "fixed delta", "physics step", "frame rate independent", "accumulator", "delta time bug"],
        ["swept_hitbox", "deterministic_replay"]
    ),
    entry!(
        "bvh_spatial",
        "Bounding Volume Hierarchy (BVH)",
        "SAH-built Bounding Volume Hierarchy (BVH) accelerating raycasts, culling, and broadphase",
        "Logarithmically prunes 3D geometry queries via nested AABB trees.",
        "engine_systems",
        ["bvh", "bounding volume", "spatial tree", "tree", "raycast fast", "broadphase"],
        ["octree_quadtree", "ray_tracing"]
    ),
    entry!(
        "spatial_hash",
        "Spatial Hash Grid",
        "O(1) cell-indexed Spatial Hash Grid for uniform-radius neighbor lookups & particle/NPC queries",
        "Speeds up dense proximity checks without pointer-chasing tree allocations.",
        "engine_systems",
        ["spatial hash", "grid lookup", "neighbor search", "proximity check", "broadphase"],
        ["bvh_spatial", "ecs_architecture"]
    ),
    entry!(
        "octree_quadtree",
        "Quadtree / Octree Partitioning",
        "pool-allocated Quadtree / Octree spatial index for multi-scale open-world streaming & queries",
        "Subdivides 2D/3D worlds hierarchically where object density varies dramatically.",
        "engine_systems",
        ["octree", "quadtree", "tree", "world partitioning", "spatial partition"],
        ["bvh_spatial", "asset_streaming"]
    ),
    entry!(
        "ccd_collision",
        "Continuous Collision Detection (CCD)",
        "swept-sphere / TOI Continuous Collision Detection preventing fast projectiles from tunneling walls",
        "Computes exact time-of-impact substeps so bullets and fast actors never clip through thin walls.",
        "engine_systems",
        ["ccd", "continuous collision", "tunneling", "bullet through wall", "fast projectile", "clipping through wall"],
        ["fixed_timestep", "swept_hitbox"]
    ),
    entry!(
        "verlet_grapple",
        "Verlet Rope, Cloth & Grapple Physics",
        "position-based Verlet / XPBD constraint solver for grappling hooks, capes, and chains",
        "Produces stable, jitter-free rope, swing, and fabric constraints under high tension.",
        "engine_systems",
        ["verlet", "xpbd", "rope", "grapple", "grappling hook", "swing", "chain physics", "cloth"],
        ["fixed_timestep", "spring_arm_camera"]
    ),
    entry!(
        "character_capsule",
        "Kinematic Character Controller (Move & Slide)",
        "capsule sweep-and-slide character controller handling step-up, slope limits, and moving platforms",
        "Provides crisp non-bouncy player movement over stairs, slopes, and elevators.",
        "engine_systems",
        ["character controller", "move and slide", "slope limit", "stairs", "moving platform", "capsule"],
        ["coyote_time", "fixed_timestep"]
    ),

    // =========================================================================
    // 5. MULTIPLAYER & NETCODE
    // =========================================================================
    entry!(
        "client_prediction",
        "Client-Side Prediction",
        "tick-stamped local client input prediction delivering zero-latency movement and actions",
        "Applies player inputs locally right away instead of waiting a full server round-trip.",
        "netcode_multiplayer",
        ["client prediction", "client side prediction", "input delay", "netcode", "multiplayer movement", "responsive multiplayer"],
        ["server_reconciliation", "rewind_lag_comp"]
    ),
    entry!(
        "server_reconciliation",
        "Server Reconciliation & Error Smoothing",
        "authoritative server-state replay over unacknowledged input ticks with exponential visual smoothing",
        "Corrects mispredictions seamlessly without jarring teleporting or rubberbanding.",
        "netcode_multiplayer",
        ["reconciliation", "rubberband", "rubberbanding", "rubber band", "desync", "snap back", "teleporting"],
        ["client_prediction", "jitter_buffer"]
    ),
    entry!(
        "rewind_lag_comp",
        "Rewind Lag Compensation",
        "bounded server-side transform history ring-buffer (<= 250 ms) for authoritative hit validation",
        "Rewinds hitboxes to what the shooter actually saw on their screen, clamped against high-ping abuse.",
        "netcode_multiplayer",
        ["lag compensation", "lag compensated", "hit reg", "hit registration", "shot behind wall", "ping", "latency"],
        ["client_prediction", "server_authority"]
    ),
    entry!(
        "snapshot_interp",
        "Snapshot Interpolation",
        "jitter-buffered remote-entity snapshot interpolation rendering smooth remote motion behind server ticks",
        "Blends between received server snapshots so other players glide smoothly even at 20–30 Hz tickrates.",
        "netcode_multiplayer",
        ["snapshot", "interpolation", "choppy players", "jittery players", "tick rate", "remote players"],
        ["jitter_buffer", "delta_compression"]
    ),
    entry!(
        "rollback_ggpo",
        "Deterministic Rollback Netcode (GGPO)",
        "checksummed deterministic state-snapshot rollback netcode for frame-exact fighting/action combat",
        "Saves/restores full simulation frames in microseconds to keep 1v1 combat crisp over distance.",
        "netcode_multiplayer",
        ["rollback", "ggpo", "fighting game netcode", "frame delay", "deterministic netcode"],
        ["fixed_timestep", "deterministic_replay"]
    ),
    entry!(
        "delta_compression",
        "Delta Bitpacking & Quantization",
        "bit-packed delta snapshots with smallest-three quaternion compression & baseline acks",
        "Cuts network bandwidth dramatically by transmitting only changed quantized fields.",
        "netcode_multiplayer",
        ["bandwidth", "bitpack", "delta compression", "network traffic", "packet size", "replication"],
        ["interest_management", "snapshot_interp"]
    ),
    entry!(
        "interest_management",
        "Network Relevancy / Interest Grid",
        "spatial grid relevancy & priority accumulators starving far entities and boosting nearby threats",
        "Scales multiplayer servers to 100+ players by only replicating what each client can perceive.",
        "netcode_multiplayer",
        ["relevancy", "interest management", "100 players", "battle royale", "mmo networking"],
        ["spatial_hash", "delta_compression"]
    ),
    entry!(
        "server_authority",
        "Server-Authoritative Validation",
        "strict server authority validating movement speed caps, cooldowns, inventory, and damage bounds",
        "Prevents client speed-hacks, infinite ammo, and forged hit claims.",
        "netcode_multiplayer",
        ["anti cheat", "anticheat", "server authority", "cheat prevention", "validate hits"],
        ["rewind_lag_comp", "server_reconciliation"]
    ),
    entry!(
        "jitter_buffer",
        "Adaptive Jitter Buffer & Redundancy",
        "adaptive playout jitter buffer with redundant trailing input commands for packet loss resilience",
        "Absorbs Wi-Fi ping spikes and dropped packets without stalling movement.",
        "netcode_multiplayer",
        ["ping spike", "ping spikes", "packet loss", "wifi lag", "jitter buffer"],
        ["snapshot_interp", "server_reconciliation"]
    ),

    // =========================================================================
    // 6. ENGINE, RUST, C++ & SYSTEMS ARCHITECTURE
    // =========================================================================
    entry!(
        "ecs_architecture",
        "Entity Component System (ECS)",
        "archetype or sparse-set Entity Component System (ECS) separating pure data from stateless systems",
        "Maximizes CPU cache locality and avoids brittle deep inheritance hierarchies.",
        "engine_systems",
        ["ecs", "entity component", "bevy", "flecs", "entt", "entity system", "components"],
        ["soa_layout", "job_system"]
    ),
    entry!(
        "soa_layout",
        "Structure-of-Arrays (SoA) Cache Layout",
        "cache-aligned Structure-of-Arrays (SoA) contiguous buffers eliminating pointer chasing",
        "Packs hot per-frame fields linearly in memory so CPU prefetchers saturate bandwidth.",
        "engine_systems",
        ["soa", "cache locality", "cache friendly", "data oriented", "dod", "pointer chasing", "l1 cache"],
        ["ecs_architecture", "arena_allocator"]
    ),
    entry!(
        "arena_allocator",
        "Arena / Frame Scratch Allocators",
        "per-frame bump arena & slab allocators eliminating heap fragmentation and per-tick mallocs",
        "Allocates temporary per-frame lists in O(1) pointer bumps and resets the whole frame at once.",
        "engine_systems",
        ["arena", "allocator", "heap churn", "garbage collection", "gc spike", "malloc", "memory allocation"],
        ["object_pooling", "soa_layout"]
    ),
    entry!(
        "object_pooling",
        "Object & Projectile Pooling",
        "pre-allocated free-list object pools reusing projectiles, VFX emitters, and audio voices",
        "Eliminates spawn/despawn frame hitches during intense combat bursts.",
        "engine_systems",
        ["object pool", "pooling", "projectile spawn lag", "spawn stutter", "reuse objects"],
        ["arena_allocator", "frame_pacing_budget"]
    ),
    entry!(
        "ring_buffer",
        "Lock-Free SPSC/MPMC Ring Buffer",
        "lock-free bounded ring-buffer command queues passing messages across audio, render, and worker threads",
        "Transfers work safely between threads without blocking mutex locks or jitter.",
        "engine_systems",
        ["ring buffer", "lock free", "spsc", "mpmc", "thread safe queue", "circular buffer"],
        ["job_system", "lockfree_audio"]
    ),
    entry!(
        "job_system",
        "Work-Stealing Job Graph (DAG)",
        "multi-core work-stealing fiber/task DAG scheduling simulation, animation, and culling in parallel",
        "Saturates all CPU cores evenly with explicit phase dependency barriers.",
        "engine_systems",
        ["job system", "multithread", "multithreaded", "worker threads", "parallel", "cpu cores", "rayon"],
        ["ring_buffer", "ecs_architecture"]
    ),
    entry!(
        "generational_handles",
        "Generation-Indexed SlotMap Handles",
        "generational index handles (`index + generation`) preventing stale-pointer use-after-free bugs",
        "Detects references to despawned entities safely in O(1) without raw pointers or GC.",
        "engine_systems",
        ["slotmap", "generational index", "dangling pointer", "stale handle", "entity id", "use after free"],
        ["ecs_architecture", "deep_seams"]
    ),
    entry!(
        "zero_copy_serialize",
        "Deterministic Binary / Schema Serialization",
        "explicitly versioned binary/JSON serialization with atomic temp-file writes",
        "Prevents save-file corruption on crashes and ensures deterministic data persistence.",
        "engine_systems",
        ["serialize", "serialization", "save file", "binary format", "corrupt save", "json save"],
        ["save_versioning", "deep_seams"]
    ),
    entry!(
        "deterministic_replay",
        "Deterministic Input Replay",
        "recorded fixed-tick input stream & PRNG seed logging for 1-click bug replay",
        "Reproduces rare gameplay or physics glitches identically frame for frame.",
        "engine_systems",
        ["replay", "deterministic", "reproduce bug", "input recording", "seed"],
        ["fixed_timestep", "minimal_repro"]
    ),
    entry!(
        "asset_streaming",
        "Async World & Asset Streaming",
        "background priority-queued HLOD/texture/chunk streaming with zero main-thread hitching",
        "Loads seamless open worlds dynamically around the camera within strict IO budgets.",
        "engine_systems",
        ["streaming", "open world", "loading hitch", "async load", "seamless world", "asset load"],
        ["octree_quadtree", "lod_nanite"]
    ),
    entry!(
        "save_versioning",
        "Backward-Compatible Save Migrations",
        "schema-versioned save envelopes with explicit vN->vN+1 migration transforms",
        "Ensures player saves survive game updates safely without crashing or losing progress.",
        "engine_systems",
        ["save migration", "save game", "backward compatible", "schema version", "update broke saves"],
        ["zero_copy_serialize", "blast_radius"]
    ),
    entry!(
        "hot_reload",
        "Data-Driven Hot-Reloading",
        "live file-watched JSON/DataTable/shader hot-reloading without restarting the game",
        "Lets designers iterate on combat frames, curves, and shaders in real time.",
        "engine_systems",
        ["hot reload", "live tweak", "designer tuning", "data driven", "config reload"],
        ["deep_seams", "shader_hlsl_glsl"]
    ),
    entry!(
        "deep_seams",
        "Deep Module Seams & Ownership",
        "deep modules hiding internal complexity behind small, well-typed ownership interfaces",
        "Keeps subsystems testable, AI-navigable, and immune to tangled shared-state bugs.",
        "engine_systems",
        ["modular", "architecture", "clean code", "refactor", "decouple", "module boundary", "spaghetti"],
        ["blast_radius", "minimal_repro"]
    ),
    entry!(
        "world_rebasing",
        "World Origin Rebasing (64-bit Coordinates)",
        "camera-relative double-precision / world-origin rebasing eliminating far-distance float jitter",
        "Prevents vertex shaking and physics drift in massive open worlds >10 km wide.",
        "engine_systems",
        ["float precision", "jitter far", "huge world", "big map", "world origin", "double precision"],
        ["asset_streaming", "fixed_timestep"]
    ),

    // =========================================================================
    // 7. AUDIO, FOLEY & VOICE DSP
    // =========================================================================
    entry!(
        "hrtf_spatial",
        "HRTF 3D Spatial Audio",
        "binaural HRTF elevation/azimuth spatialization with logarithmic distance roll-off",
        "Lets players pinpoint footsteps, gunshots, and threats accurately in 3D headphones.",
        "audio_dsp",
        ["spatial audio", "3d audio", "hrtf", "binaural", "footstep direction", "surround sound"],
        ["audio_occlusion", "voice_stealing"]
    ),
    entry!(
        "audio_occlusion",
        "Raycast Audio Occlusion & Reverb",
        "geometry-raycast low-pass occlusion filters with smooth cross-faded room reverb sends",
        "Muffles sounds realistically behind walls and opens reverb smoothly in caves/halls.",
        "audio_dsp",
        ["audio occlusion", "muffled behind wall", "reverb", "echo", "room acoustics"],
        ["hrtf_spatial", "lockfree_audio"]
    ),
    entry!(
        "voice_stealing",
        "Voice-Stealing & Bus Priority Mixing",
        "priority-ranked active voice pools with micro fade-outs preventing audio channel blowout",
        "Caps simultaneous sounds cleanly so vital combat cues cut through busy firefights.",
        "audio_dsp",
        ["too many sounds", "audio clipping", "voice limit", "audio ducking", "mixer priority"],
        ["lufs_norm", "lockfree_audio"]
    ),
    entry!(
        "adaptive_music",
        "Adaptive Vertical/Horizontal Music Stems",
        "beat-quantized music layer cross-fades tied to combat intensity & boss phase transitions",
        "Builds seamless musical tension between exploration, combat, and victory states.",
        "audio_dsp",
        ["adaptive music", "dynamic music", "combat music", "music transition", "stems"],
        ["ai_director", "voice_stealing"]
    ),
    entry!(
        "foley_surfaces",
        "Surface-Tagged Impact & Footstep Foley",
        "physics-material-mapped randomized pitch/gain foley variations avoiding machine-gun repetition",
        "Automatically matches footsteps and scrapes to stone, mud, metal, wood, or water.",
        "audio_dsp",
        ["foley", "footsteps", "sound effects", "sfx", "repetitive sound", "impact sound"],
        ["hrtf_spatial", "hitstop"]
    ),
    entry!(
        "dsp_noise_suppression",
        "Voice DSP Noise Suppression & High-Pass",
        "real-time 80 Hz high-pass biquad, adaptive noise-floor gate, and soft limiter",
        "Strips room fan hum, keyboard clicks, and DC rumble while keeping voice speech crisp.",
        "audio_dsp",
        ["noise suppression", "remove background noise", "mic noise", "fan noise", "clear voice", "de-noise", "noise gate"],
        ["lockfree_audio", "lufs_norm"]
    ),
    entry!(
        "lufs_norm",
        "LUFS Loudness & Peak Limiting",
        "ITU-R BS.1770 LUFS target loudness calibration with true-peak soft limiting (<= -1 dBTP)",
        "Keeps dialogue, SFX, and voice output consistent without ear-piercing peaks.",
        "audio_dsp",
        ["lufs", "loudness", "volume normalization", "clipping", "quiet audio", "limiter"],
        ["voice_stealing", "dsp_noise_suppression"]
    ),
    entry!(
        "lockfree_audio",
        "Lock-Free Real-Time Audio Callback",
        "zero-allocation, mutex-free hardware audio render callback driven via SPSC ring buffers",
        "Prevents crackles, pops, and xrun dropouts on audio hardware threads.",
        "audio_dsp",
        ["audio crackle", "audio stutter", "xrun", "audio callback", "wasapi", "cpal"],
        ["ring_buffer", "dsp_noise_suppression"]
    ),

    // =========================================================================
    // 8. UI / UX, WEB & DESKTOP ENGINEERING
    // =========================================================================
    entry!(
        "virtualized_list",
        "Windowed List Virtualization",
        "fixed/measured-height viewport virtualization keeping DOM/widget count O(visible_rows)",
        "Keeps scrolling silky at 60+ fps across 10,000+ inventory, log, or search entries.",
        "ui_app",
        ["big list", "huge table", "slow scroll", "virtualized", "thousands of rows", "laggy list"],
        ["debounced_search", "frame_pacing_budget"]
    ),
    entry!(
        "keyboard_first",
        "Keyboard-First Shortcuts & Focus",
        "predictable tab order, global/local shortcut chords, Escape dismissal, and visible focus rings",
        "Makes desktop and game menus fast to operate with keyboard/gamepad as well as mouse.",
        "ui_app",
        ["keyboard shortcut", "hotkey", "tab navigation", "controller menu", "focus ring", "accessibility"],
        ["zero_cls", "diegetic_hud"]
    ),
    entry!(
        "optimistic_ui",
        "Optimistic State & Error Recovery",
        "optimistic UI updates with rollback on async failure and explicit loading/empty/error states",
        "Feels instant to users while guaranteeing honest recovery when IPC or network calls fail.",
        "ui_app",
        ["optimistic", "loading state", "error state", "spinner", "responsive ui", "state sync"],
        ["deep_seams"]
    ),
    entry!(
        "zero_cls",
        "Zero Layout Shift & Visual Hierarchy",
        "reserved container geometry preventing layout jumps alongside high-contrast typographic hierarchy",
        "Stops buttons and text from jumping under the cursor while async data loads.",
        "ui_app",
        ["layout shift", "jumping ui", "clean ui", "modern ui", "ui polish", "dashboard"],
        ["keyboard_first", "optimistic_ui"]
    ),
    entry!(
        "diegetic_hud",
        "Diegetic & Minimalist HUD",
        "contextual fade-in HUD widgets and world-space diegetic indicators reducing screen clutter",
        "Keeps players immersed in the world while surfacing critical health/posture info immediately.",
        "ui_app",
        ["hud", "minimal hud", "diegetic", "health bar", "crosshair", "game ui", "ui clutter"],
        ["keyboard_first", "haptics_rumble"]
    ),
    entry!(
        "debounced_search",
        "Debounced Fuzzy Live Search",
        "cancellation-safe debounced fuzzy prefix/Levenshtein search with instant highlighted matches",
        "Updates live suggestions smoothly as the user types or speaks without redundant work.",
        "ui_app",
        ["live search", "autocomplete", "fuzzy search", "suggestions", "typeahead", "instant filter"],
        ["virtualized_list", "deep_seams"]
    ),

    // =========================================================================
    // 9. DEBUGGING, PROFILING & QUALITY (pstack discipline)
    // =========================================================================
    entry!(
        "minimal_repro",
        "Minimal Reproduction Harness (pstack /tdd)",
        "isolated failing reproduction test proving the exact bug trigger before touching implementation",
        "Eliminates guesswork by locking the defect into an automated repeatable check first.",
        "debug_perf",
        ["reproduce", "repro", "fix bug", "bug fix", "broken", "weird glitch", "intermittent"],
        ["tdd_loop", "blast_radius"]
    ),
    entry!(
        "tdd_loop",
        "Red-Green-Refactor Verification",
        "strict failing-test -> minimal fix -> passing-regression-suite loop with zero relaxed assertions",
        "Guarantees new features and bug fixes actually pass real behavioral invariants.",
        "debug_perf",
        ["tdd", "unit test", "integration test", "test suite", "verify fix", "regression test"],
        ["minimal_repro", "invariant_guards"]
    ),
    entry!(
        "flamegraph_profiling",
        "CPU/GPU Flamegraph & Trace Profiling",
        "instrumented Tracy/RenderDoc/PIX/flamegraph capture isolating top critical-path hotspots",
        "Targets real measured bottlenecks instead of micro-optimizing cold code.",
        "debug_perf",
        ["profile", "profiler", "flamegraph", "bottleneck", "find lag", "why slow", "cpu spike"],
        ["frame_pacing_budget", "p95_telemetry"]
    ),
    entry!(
        "p95_telemetry",
        "Frame-Time P95/P99 Telemetry",
        "percentile frame-time & allocation histograms (P50 / P95 / P99) verifying worst-case smoothness",
        "Catches rare micro-stutters hidden by misleading average FPS numbers.",
        "debug_perf",
        ["p95", "p99", "microstutter", "micro stutter", "benchmark", "metrics", "telemetry"],
        ["flamegraph_profiling", "frame_pacing_budget"]
    ),
    entry!(
        "blast_radius",
        "Blast-Radius Dependency Audit",
        "full downstream caller, shared-state, and schema compatibility impact analysis prior to refactor",
        "Prevents fixing one subsystem while silently breaking three adjacent modules.",
        "debug_perf",
        ["refactor", "blast radius", "break other code", "side effects", "rewrite", "cleanup"],
        ["deep_seams", "tdd_loop"]
    ),
    entry!(
        "sanitizers_memory",
        "Sanitizers & Race/Leak Checks (ASan / TSan)",
        "AddressSanitizer, ThreadSanitizer, and bounds-check validation across multi-threaded paths",
        "Exposes silent memory corruption, buffer overflows, and data races before shipping.",
        "debug_perf",
        ["memory leak", "crash", "segfault", "race condition", "deadlock", "data race", "asan", "tsan"],
        ["ring_buffer", "minimal_repro"]
    ),
    entry!(
        "invariant_guards",
        "Explicit Invariant & State Guardrails",
        "compile-time strong types + debug/runtime invariant assertions failing loudly at corrupt boundaries",
        "Stops invalid states from propagating silently downstream into obscure crashes.",
        "debug_perf",
        ["edge case", "edge cases", "crash proof", "fail safe", "validation", "guardrails"],
        ["tdd_loop", "deep_seams"]
    ),
    entry!(
        "seeded_tests",
        "Seeded Deterministic Property Tests",
        "PRNG-seeded fuzz/property tests validating invariants across thousands of random permutations",
        "Uncovers rare timing, RNG, or state-order edge cases automatically.",
        "debug_perf",
        ["fuzz", "property test", "random test", "stress test", "1000 runs"],
        ["deterministic_replay", "tdd_loop"]
    ),

    // =========================================================================
    // 10. GENERAL PRECISION ENGINEERING UPGRADES
    // =========================================================================
    entry!(
        "general_realistic",
        "Physically Grounded Fidelity",
        "physically grounded fidelity backed by measurable lighting, material, and audio-feedback targets",
        "Translates 'make it look/feel realistic' into concrete rendering, animation, and audio criteria.",
        "general",
        ["realistic", "photorealistic", "life like", "lifelike", "immersive", "next gen", "aaa"],
        ["global_illumination", "pbr_materials", "hrtf_spatial"]
    ),
    entry!(
        "general_smooth",
        "Bounded Frame-Time Smoothness",
        "interpolated, hysteresis-damped transitions within a strict per-frame millisecond budget",
        "Translates 'smooth' into concrete frame-pacing and interpolation guarantees.",
        "general",
        ["smooth", "buttery", "fluid", "silky", "no stutter"],
        ["frame_pacing_budget", "spring_arm_camera"]
    ),
    entry!(
        "general_fast",
        "Sub-Millisecond Critical-Path Efficiency",
        "cache-local, zero-allocation hot-path execution measured by empirical benchmarks",
        "Translates 'fast' into verifiable latency and memory-allocation constraints.",
        "general",
        ["fast", "blazing", "snappy", "instant", "speed", "performant"],
        ["soa_layout", "flamegraph_profiling"]
    ),
    entry!(
        "general_smart",
        "Context-Aware Deterministic Reasoning",
        "heuristic-scored, context-disambiguated state evaluation with explainable rules",
        "Translates 'smart' into transparent scoring, state graphs, and edge-case behavior.",
        "general",
        ["smart", "intelligent", "clever", "adaptive", "guesses what i want"],
        ["utility_ai", "debounced_search"]
    ),
    entry!(
        "general_offline",
        "Zero-Key Local-First Execution",
        "self-contained offline-capable execution requiring zero external API keys or cloud round-trips",
        "Guarantees privacy, zero recurring API costs, and instant local responsiveness.",
        "general",
        ["offline", "local", "no api", "in app", "in-app", "zero key", "privacy"],
        ["dsp_noise_suppression", "deep_seams"]
    ),
    entry!(
        "static_recompilation",
        "Static Binary Recompilation",
        "static binary recompilation translating console PowerPC/x86 machine code and syscalls to native x86_64 C/C++",
        "Ports legacy console binaries (Xbox 360, PS3, Wii) cleanly to native PC executables without fragile dynamic JIT.",
        "engine_systems",
        ["recompile", "recompilation", "static recompilation", "xbox", "xbox 360", "powerpc", "porting it over", "port to pc", "console port", "decompile"],
        ["fps_unlock_uncap", "graphics_api_translation"]
    ),
    entry!(
        "fps_unlock_uncap",
        "Frame Rate Unlocking (60+ FPS Uncap)",
        "uncapped frame-rate execution eliminating 30 FPS VBlank waits, hardcoded Sleep barriers, and tick-coupled frame pacing",
        "Raises legacy 30 FPS caps safely to 60/120+ FPS while keeping physics, animations, and timers consistent.",
        "engine_systems",
        ["above 30 fps", "over 30 fps", "30 fps", "60 fps", "uncap fps", "unlock frame rate", "unlock framerate", "framerate cap", "frame rate unlock", "higher fps"],
        ["delta_time_decoupling", "frame_pacing_budget"]
    ),
    entry!(
        "graphics_api_translation",
        "Graphics API Translation Layer (D3D12 / Vulkan)",
        "modern D3D12/Vulkan translation layer mapping fixed-function/Xenos GPU draw calls and microcode shaders cleanly",
        "Replaces legacy console GPU pipelines with low-overhead PC command lists and compiled PSO caches.",
        "graphics_shaders",
        ["directx", "d3d9", "d3d11", "d3d12", "vulkan", "xenos", "shader translation", "port to pc", "pc port"],
        ["shader_hlsl_glsl", "frame_pacing_budget"]
    ),
    entry!(
        "delta_time_decoupling",
        "Delta-Time & Simulation Tick Decoupling",
        "fixed-timestep simulation accumulator with interpolated render state decoupling physics speed from 30/60+ FPS render rates",
        "Prevents double-speed physics, broken jump arcs, or sped-up timers when unlocking frame rates above 30 FPS.",
        "engine_systems",
        ["30 fps physics", "speed up at 60", "delta time", "tied to framerate", "frame rate independent", "above 30 fps", "over 30 fps"],
        ["fixed_timestep", "fps_unlock_uncap"]
    ),
];

/// Splits CamelCase, snake_case, and Unreal/C++ prefixed identifiers into lowercase words
/// (e.g. `UShadowCascadePass` -> `"shadow cascade pass"`).
pub fn split_identifier_words(ident: &str) -> String {
    let trimmed = ident.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    // Strip common single-letter Unreal / C++ type prefixes like `U`, `A`, `F`, `E`, `S`, `I`
    let chars: Vec<char> = trimmed.chars().collect();
    let base = if chars.len() >= 3
        && matches!(chars[0], 'U' | 'A' | 'F' | 'E' | 'S' | 'I')
        && chars[1].is_uppercase()
        && chars[2].is_lowercase()
    {
        &trimmed[1..]
    } else {
        trimmed
    };

    let mut out = String::with_capacity(base.len() + 8);
    let bchars: Vec<char> = base.chars().collect();
    for (idx, &ch) in bchars.iter().enumerate() {
        if !ch.is_alphanumeric() {
            if !out.ends_with(' ') && !out.is_empty() {
                out.push(' ');
            }
            continue;
        }
        if idx > 0 {
            let prev = bchars[idx - 1];
            let next = bchars.get(idx + 1).copied();
            let boundary = (ch.is_uppercase() && prev.is_lowercase())
                || (ch.is_uppercase()
                    && prev.is_uppercase()
                    && next.is_some_and(|n| n.is_lowercase()))
                || (ch.is_ascii_digit() && prev.is_alphabetic());
            if boundary && !out.ends_with(' ') && !out.is_empty() {
                out.push(' ');
            }
        }
        for lc in ch.to_lowercase() {
            out.push(lc);
        }
    }

    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Pure-Rust normalized Levenshtein similarity in [0.0, 1.0].
pub fn levenshtein_similarity(a: &str, b: &str) -> f32 {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let la = a_chars.len();
    let lb = b_chars.len();
    if la == 0 && lb == 0 {
        return 1.0;
    }
    let max_len = la.max(lb);
    if max_len == 0 {
        return 1.0;
    }

    let mut prev: Vec<usize> = (0..=lb).collect();
    let mut curr = vec![0usize; lb + 1];

    for (i, &ca) in a_chars.iter().enumerate() {
        curr[0] = i + 1;
        for (j, &cb) in b_chars.iter().enumerate() {
            let cost = usize::from(ca != cb);
            curr[j + 1] = (curr[j] + 1)
                .min(prev[j + 1] + 1)
                .min(prev[j] + cost);
        }
        prev.copy_from_slice(&curr);
    }

    let dist = prev[lb];
    1.0 - (dist as f32 / max_len as f32)
}

/// Context-disambiguated dictionary lookup over spoken/draft wording.
/// Evaluates unigrams, bigrams, trigrams, exact phrases, and fuzzy Whisper-mishearing matches,
/// weighted by the prompt's active domain(s) and scanned EngineProfile.
pub fn match_spoken_words(
    transcript: &str,
    domain_ids: &[&str],
    profile: Option<&EngineProfile>,
    max_matches: usize,
) -> Vec<DictionaryMatch> {
    let clean = transcript.trim().to_lowercase();
    if clean.is_empty() || max_matches == 0 {
        return Vec::new();
    }

    let words: Vec<String> = clean
        .split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_')
        .filter(|w| !w.is_empty())
        .map(ToString::to_string)
        .collect();

    if words.is_empty() {
        return Vec::new();
    }

    // Build 1-, 2-, 3-, and 4-word spoken n-grams for matching
    let mut ngrams: Vec<String> = Vec::with_capacity(words.len() * 4);
    for w in &words {
        if w.len() >= 2 {
            ngrams.push(w.clone());
        }
    }
    for win in words.windows(2) {
        ngrams.push(format!("{} {}", win[0], win[1]));
    }
    for win in words.windows(3) {
        ngrams.push(format!("{} {} {}", win[0], win[1], win[2]));
    }
    for win in words.windows(4) {
        ngrams.push(format!("{} {} {} {}", win[0], win[1], win[2], win[3]));
    }

    let engine_hint_text = profile
        .map(|p| {
            format!(
                "{} {} {}",
                p.detected_engines.join(" "),
                p.subsystems.join(" "),
                p.keywords
                    .iter()
                    .take(20)
                    .map(|k| k.term.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            )
            .to_lowercase()
        })
        .unwrap_or_default();

    let mut matches: Vec<DictionaryMatch> = Vec::new();

    for entry in DICTIONARY_ENTRIES {
        let mut best_score: u32 = 0;
        let mut best_token = String::new();
        let mut best_kind = "phrase";

        for &trig in entry.triggers {
            let trig_lower = trig.to_lowercase();

            // 1. Exact n-gram / word match
            if ngrams.iter().any(|ng| ng == &trig_lower) {
                let score = 40 + (trig_lower.len() as u32).min(18);
                if score > best_score {
                    best_score = score;
                    best_token = trig.to_string();
                    best_kind = if trig_lower.contains(' ') { "phrase" } else { "exact" };
                }
                continue;
            }

            // 2. Multi-word phrase containment
            if trig_lower.contains(' ') && clean.contains(&trig_lower) {
                let score = 34 + (trig_lower.len() as u32).min(14);
                if score > best_score {
                    best_score = score;
                    best_token = trig.to_string();
                    best_kind = "phrase";
                }
                continue;
            }

            // 3. Fuzzy Whisper mishearing / near-word match (guarded to len >= 6 to prevent false positives)
            if trig_lower.len() >= 6 {
                let trig_words = trig_lower.split_whitespace().count();
                for ng in &ngrams {
                    if ng.len() < 5 {
                        continue;
                    }
                    let ng_words = ng.split_whitespace().count();
                    if ng_words != trig_words {
                        continue;
                    }
                    let sim = levenshtein_similarity(ng, &trig_lower);
                    if sim >= 0.78 {
                        let score = 22 + ((sim - 0.75) * 60.0).round() as u32;
                        if score > best_score {
                            best_score = score;
                            best_token = ng.clone();
                            best_kind = "fuzzy";
                        }
                    } else {
                        let (ng_p1, _) = phonetic::phrase_phonetic_key(ng);
                        let (tr_p1, _) = phonetic::phrase_phonetic_key(&trig_lower);
                        if ng_p1.len() >= 5 && ng_p1 == tr_p1 && sim >= 0.52 {
                            let score = 24 + (sim * 25.0).round() as u32;
                            if score > best_score {
                                best_score = score;
                                best_token = ng.clone();
                                best_kind = "fuzzy";
                            }
                        }
                    }
                }
            }
        }

        if best_score == 0 {
            continue;
        }

        // Context disambiguation bonus: prefers entries aligned with the prompt's active domain(s)
        // and/or local scanned EngineProfile!
        if domain_ids.contains(&entry.domain) {
            best_score += 24;
        } else if entry.domain == "general" {
            best_score += 4;
        }

        if !engine_hint_text.is_empty()
            && entry
                .triggers
                .iter()
                .any(|t| t.len() >= 4 && engine_hint_text.contains(t))
        {
            best_score += 12;
        }

        // Extra preference when entry explicitly distinguishes AI "tree" vs spatial "tree"
        if best_token == "tree" {
            if clean.contains("ai")
                || clean.contains("enemy")
                || clean.contains("npc")
                || clean.contains("behavior")
                || clean.contains("combat")
            {
                if entry.id == "behavior_tree" {
                    best_score += 25;
                }
            } else if clean.contains("physics")
                || clean.contains("ray")
                || clean.contains("cull")
                || clean.contains("world")
                || clean.contains("collision")
                || clean.contains("spatial")
            {
                if entry.id == "bvh_spatial" || entry.id == "octree_quadtree" {
                    best_score += 25;
                }
            }
        }

        matches.push(DictionaryMatch {
            spoken_token: best_token,
            canonical: entry.canonical.to_string(),
            prompt_phrase: entry.prompt_phrase.to_string(),
            definition: entry.definition.to_string(),
            domain: entry.domain.to_string(),
            score: best_score,
            match_kind: best_kind.to_string(),
        });
    }

    // Auto-learned dictionary matching against scanned EngineProfile symbols & subsystems
    if let Some(p) = profile {
        let mut engine_terms: Vec<&str> = Vec::new();
        engine_terms.extend(p.symbols.iter().take(120).map(String::as_str));
        engine_terms.extend(p.subsystems.iter().take(30).map(String::as_str));

        for sym in engine_terms {
            let sym_trim = sym.trim();
            if sym_trim.len() < 4 {
                continue;
            }
            let sym_lower = sym_trim.to_lowercase();
            let sym_words = split_identifier_words(sym_trim);
            let sym_word_count = sym_words.split_whitespace().count();

            let mut best_score = 0u32;
            let mut best_token = String::new();

            if clean.contains(&sym_lower) {
                best_score = 92;
                best_token = sym_trim.to_string();
            } else if sym_words.len() >= 6 && (1..=4).contains(&sym_word_count) {
                if ngrams.iter().any(|ng| ng == &sym_words) {
                    best_score = 88;
                    best_token = sym_words.clone();
                } else {
                    for ng in &ngrams {
                        if ng.len() < 5 || ng.split_whitespace().count() != sym_word_count {
                            continue;
                        }
                        let sim = levenshtein_similarity(ng, &sym_words);
                        if sim >= 0.76 {
                            let s = 68 + ((sim - 0.75) * 60.0).round() as u32;
                            if s > best_score {
                                best_score = s;
                                best_token = ng.clone();
                            }
                        }
                    }
                }
            }

            if best_score > 0 {
                matches.push(DictionaryMatch {
                    spoken_token: best_token,
                    canonical: sym_trim.to_string(),
                    prompt_phrase: format!(
                        "Integrate cleanly with scanned `{sym_trim}` in '{}'",
                        p.name
                    ),
                    definition: format!(
                        "Auto-learned engine symbol `{sym_trim}` ({sym_words}) from scanned '{}'.",
                        p.name
                    ),
                    domain: "engine_symbol".to_string(),
                    score: best_score,
                    match_kind: "engine_symbol".to_string(),
                });
            }
        }
    }

    matches.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.canonical.cmp(&b.canonical))
    });

    let mut deduped = Vec::new();
    let mut seen = HashSet::new();
    for m in matches {
        if seen.insert(m.canonical.to_lowercase()) {
            deduped.push(m);
        }
        if deduped.len() >= max_matches {
            break;
        }
    }

    deduped
}

pub fn find_entry_by_id(id: &str) -> Option<&'static DictEntry> {
    DICTIONARY_ENTRIES.iter().find(|e| e.id == id)
}

pub fn find_entry_by_canonical(canonical: &str) -> Option<&'static DictEntry> {
    DICTIONARY_ENTRIES
        .iter()
        .find(|e| e.canonical.eq_ignore_ascii_case(canonical))
}

/// Browse/search the entire built-in dictionary in the Dictionary UI tab.
pub fn search_dictionary(query: &str, limit: usize) -> Vec<DictionaryMatch> {
    let q = query.trim().to_lowercase();
    let max_out = limit.clamp(1, DICTIONARY_ENTRIES.len());

    if q.is_empty() {
        return DICTIONARY_ENTRIES
            .iter()
            .take(max_out)
            .map(|e| DictionaryMatch {
                spoken_token: e.triggers.first().copied().unwrap_or("").to_string(),
                canonical: e.canonical.to_string(),
                prompt_phrase: e.prompt_phrase.to_string(),
                definition: e.definition.to_string(),
                domain: e.domain.to_string(),
                score: 100,
                match_kind: "catalog".to_string(),
            })
            .collect();
    }

    let mut scored: Vec<(u32, &DictEntry)> = Vec::new();
    for entry in DICTIONARY_ENTRIES {
        let mut score: u32 = 0;
        let can_l = entry.canonical.to_lowercase();
        let def_l = entry.definition.to_lowercase();
        if can_l.contains(&q) {
            score += 60;
        }
        if entry.triggers.iter().any(|t| t.contains(&q)) {
            score += 45;
        }
        if def_l.contains(&q) || entry.domain.contains(&q) {
            score += 20;
        }
        if score == 0 && q.len() >= 5 {
            let sim = levenshtein_similarity(&q, &can_l);
            if sim >= 0.70 {
                score += (sim * 30.0) as u32;
            }
        }
        if score > 0 {
            scored.push((score, entry));
        }
    }

    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.canonical.cmp(&b.1.canonical)));
    scored
        .into_iter()
        .take(max_out)
        .map(|(score, e)| DictionaryMatch {
            spoken_token: e.triggers.first().copied().unwrap_or("").to_string(),
            canonical: e.canonical.to_string(),
            prompt_phrase: e.prompt_phrase.to_string(),
            definition: e.definition.to_string(),
            domain: e.domain.to_string(),
            score,
            match_kind: "search".to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_whisper_mishearing_and_bounce_light_to_global_illumination() {
        let m1 = match_spoken_words(
            "I want realistic global elimination with bounce light in my game",
            &["graphics_shaders"],
            None,
            5,
        );
        assert!(!m1.is_empty());
        assert_eq!(m1[0].canonical, "Global Illumination (GI)");
    }

    #[test]
    fn disambiguates_word_tree_by_prompt_context() {
        let ai_matches = match_spoken_words(
            "Build an enemy AI tree for combat squad tactics",
            &["game_combat"],
            None,
            4,
        );
        assert!(ai_matches
            .iter()
            .any(|m| m.canonical == "Behavior Tree (BT)"));

        let spatial_matches = match_spoken_words(
            "Build a spatial physics raycast tree for open world collision",
            &["engine_systems"],
            None,
            4,
        );
        assert!(spatial_matches
            .iter()
            .any(|m| m.canonical.contains("BVH") || m.canonical.contains("Octree")));
    }

    #[test]
    fn searches_whole_dictionary_catalog() {
        let all = search_dictionary("", 200);
        assert!(all.len() >= 80);

        let gi = search_dictionary("illumination", 10);
        assert_eq!(gi[0].canonical, "Global Illumination (GI)");
    }

    #[test]
    fn matches_auto_learned_engine_symbol_from_phonetic_speech() {
        use crate::models::EngineProfile;
        let profile = EngineProfile {
            id: "ue5-test".to_string(),
            name: "UE5Game".to_string(),
            root_path: "C:/Game".to_string(),
            detected_engines: vec!["Unreal Engine".to_string()],
            primary_languages: vec!["C++".to_string()],
            file_count: 100,
            scanned_at: "2026-01-01".to_string(),
            subsystems: vec!["Rendering".to_string()],
            keywords: Vec::new(),
            symbols: vec![
                "UShadowCascadePass".to_string(),
                "ParryWindowController".to_string(),
            ],
            architecture_notes: Vec::new(),
            ..Default::default()
        };

        assert_eq!(split_identifier_words("UShadowCascadePass"), "shadow cascade pass");
        let matches = match_spoken_words(
            "Please optimize shadow cascade past for 60 fps",
            &["graphics_shaders"],
            Some(&profile),
            6,
        );
        assert!(matches
            .iter()
            .any(|m| m.canonical == "UShadowCascadePass" && m.match_kind == "engine_symbol"));
    }
}
