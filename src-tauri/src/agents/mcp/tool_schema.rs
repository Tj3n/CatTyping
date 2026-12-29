//! The MCP tools as `tools/list` describes them.

use super::reminder_tool::reminder_tools;
use super::settings_tool::{hat_choices, BUBBLE_STYLES, NECKWEAR};
use crate::agents::coat_tools;
use crate::config::MODEL_COAT_IDS;
use cat_core::behaviour::MUSIC_BOX_TYPES;
use cat_core::looks::{CAPE_HEMS, CAPE_PATTERNS};
use serde_json::{json, Value};

pub(super) fn cat_skin_properties_schema() -> Value {
    let mut map = serde_json::Map::new();
    let core = json!({
        "id": { "type": "string", "description": "Unique lowercase slug ID, e.g. 'bengal-tiger', 'tibetan-fox', 'my-calico'" },
        "name": { "type": "string", "description": "Display name shown in menu, e.g. 'Tiger', 'Fennec', 'My calico'" },
        "emoji": { "type": "string", "description": "Optional emoji badge, e.g. '🐱', '🐯', '🦊'" },
        "furColor": { "type": "string", "description": "Base coat hex color, e.g. '#f2a452'" },
        "furSecondaryColor": { "type": "string" },
        "outlineColor": { "type": "string", "description": "Outer stroke hex color for light coats, e.g. '#5d5148'" },
        "legLineColor": { "type": "string" },
        "pattern": { "type": "string", "enum": ["solid", "bicolor", "tuxedo", "tabby", "calico", "siamese"] },
        "maskColor": { "type": "string" },
        "foreheadBridgeColor": { "type": "string" },
        "flankColor": { "type": "string" },
        "bellyBibColor": { "type": "string" },
        "stripeColor": { "type": "string" },
        "calicoPatchColor": { "type": "string" },
        "earOuterColor": { "type": "string" },
        "earTipColor": { "type": "string" },
        "earInnerColor": { "type": "string" },
        "earTuftColor": { "type": "string" },
        "tailColor": { "type": "string" },
        "tailTipColor": { "type": "string" },
        "tailFluffy": { "type": "boolean" },
        "tailStripes": { "type": "boolean" },
        "tailBands": { "type": "boolean", "description": "Four wide tail bands in stripeColor (else tailTipColor); drawn instead of the thin tailStripes rings." },
        "eyeColorTop": { "type": "string" },
        "eyeColorBottom": { "type": "string" },
        "rightEyeColorTop": { "type": "string", "description": "Heterochromia (odd-eyed): optional viewer-right eye top iris hex color" },
        "rightEyeColorBottom": { "type": "string", "description": "Heterochromia (odd-eyed): optional viewer-right eye bottom iris hex color" },
        "pupilColor": { "type": "string" },
        "eyeCatchlight": { "type": "boolean" },
        "eyeRimColor": { "type": "string" },
        "squintColor": { "type": "string" },
        "squintGlowColor": { "type": "string" },
        "noseColor": { "type": "string" },
        "mouthColor": { "type": "string" },
        "blushColor": { "type": "string" },
        "whiskerColor": { "type": "string" },
        "eyebrowColor": { "type": "string", "description": "Optional eyebrow CSS color" },
        "armColor": { "type": "string" },
        "pawColor": { "type": "string" },
        "pawOutlineColor": { "type": "string" },
        "armCreaseColor": { "type": "string" },
        "accentColor": { "type": "string", "description": "Pressed key & clicked mouse highlight hex color" },
        "accentSideColor": { "type": "string" }
    });
    let sculpting = json!({
        "faceShape": { "type": "string", "enum": ["round", "square", "wide", "fox", "oval"], "description": "Head silhouette: round (cat), square (Tibetan fox), wide (tiger/bear), fox (pointed chin), oval (bunny/capybara)" },
        "headWidth": { "type": "number", "minimum": 0.78, "maximum": 1.32, "description": "Horizontal head width multiplier (default 1.0)" },
        "jawSquareness": { "type": "number", "minimum": 0.0, "maximum": 1.0, "description": "Jawline & cheek squareness (0.0 round .. 1.0 boxy square face)" },
        "earShape": { "type": "string", "enum": ["cat", "round", "tall", "small", "wide", "folded", "floppy"], "description": "Ear silhouette: cat, round (tiger/bear/panda), tall (fox/bunny), small (Tibetan fox), wide (fennec), folded (Scottish Fold), floppy (lop bunny)" },
        "earScale": { "type": "number", "minimum": 0.55, "maximum": 1.55, "description": "Ear size multiplier (default 1.0)" },
        "earSpacing": { "type": "number", "minimum": 0.70, "maximum": 1.35, "description": "Horizontal ear spread multiplier (default 1.0)" },
        "earTilt": { "type": "number", "minimum": -0.45, "maximum": 0.65, "description": "Extra outward ear tilt in radians (-0.45 upright .. +0.65 outward/droopy)" },
        "eyeSquint": { "type": "number", "minimum": 0.0, "maximum": 0.75, "description": "Resting upper-eyelid droop for deadpan/cool gaze (e.g. 0.50 for Tibetan fox)" },
        "eyeScale": { "type": "number", "minimum": 0.55, "maximum": 1.45, "description": "Overall eye size multiplier (default 1.0)" },
        "eyeAspect": { "type": "number", "minimum": 0.60, "maximum": 1.40, "description": "Eye height/width ratio (<1.0 sleek narrow almond, >1.0 big tall round eyes)" },
        "eyeSpacing": { "type": "number", "minimum": 0.72, "maximum": 1.35, "description": "Horizontal distance between eyes (0.72 close-set .. 1.35 wide-set)" },
        "eyeOffsetY": { "type": "number", "minimum": -1.0, "maximum": 1.0, "description": "Vertical eye placement (-1.0 higher .. +1.0 lower cute baby face)" },
        "eyeTilt": { "type": "number", "minimum": -0.50, "maximum": 0.50, "description": "Outer eye corner slant in radians (-0.50 droopy .. +0.50 upturned fox)" },
        "pupilShape": { "type": "string", "enum": ["oval", "round", "slit", "dot", "star"], "description": "Pupil style: oval (classic cat), round (big anime), slit (sharp vertical cat slit), dot (tiny kawaii bead), star (4-point star sparkle)" },
        "pupilScale": { "type": "number", "minimum": 0.40, "maximum": 1.45, "description": "Pupil size multiplier (default 1.0)" },
        "noseShape": { "type": "string", "enum": ["cat", "round", "wide", "small", "none"], "description": "Nose shape: cat (triangle), round (bear button), wide (tiger/capybara), small (tiny dot), none (hidden)" },
        "noseScale": { "type": "number", "minimum": 0.50, "maximum": 1.80, "description": "Nose size multiplier (default 1.0)" },
        "noseOffsetY": { "type": "number", "minimum": -1.0, "maximum": 1.0, "description": "Vertical nose placement (-1.0 higher .. +1.0 lower)" },
        "mouthShape": { "type": "string", "enum": ["w", "smile", "flat", "open", "blep", "none"], "description": "Mouth style: w (classic :3 cat), smile (happy U smile), flat (deadpan straight), open (tiny o), blep (cute sticking-out pink tongue), none (hidden)" },
        "mouthScale": { "type": "number", "minimum": 0.55, "maximum": 1.70, "description": "Mouth size/width multiplier (default 1.0)" },
        "mouthOffsetY": { "type": "number", "minimum": -1.0, "maximum": 1.0, "description": "Vertical mouth placement (-1.0 higher .. +1.0 lower)" },
        "whiskerLength": { "type": "number", "minimum": 0.0, "maximum": 1.60, "description": "Whisker length multiplier (0.0 hides whiskers .. 1.60 long whiskers)" },
        "eyebrowStyle": { "type": "string", "enum": ["none", "soft", "thick", "angry", "worried"], "description": "Eyebrow style: none, soft (thin arch), thick (bold dot brows), angry (fierce), worried (droopy inner)" },
        "blushAlways": { "type": "boolean", "description": "Keep soft rosy cheek blush permanently visible even when not being petted" },
        "blushScale": { "type": "number", "minimum": 0.50, "maximum": 1.60, "description": "Cheek blush size multiplier (default 1.0)" },
        "bodyChubbiness": { "type": "number", "minimum": 0.80, "maximum": 1.25, "description": "Torso chubbiness multiplier (default 1.0)" },
        "spots": {
            "type": "array",
            "description": "Custom cat markings/spots. rx/ry are in 2D canvas px (recommended 6..42).",
            "items": {
                "type": "object",
                "required": ["part", "x", "y", "rx", "ry", "color"],
                "properties": {
                    "part": { "type": "string", "enum": ["head", "body", "leftArm", "rightArm"] },
                    "x": { "type": "number" },
                    "y": { "type": "number" },
                    "rx": { "type": "number" },
                    "ry": { "type": "number" },
                    "rotation": { "type": "number" },
                    "color": { "type": "string" },
                    "opacity": { "type": "number" }
                }
            }
        }
    });
    if let Value::Object(m) = core {
        map.extend(m);
    }
    if let Value::Object(m) = sculpting {
        map.extend(m);
    }
    Value::Object(map)
}

pub(super) fn tool_definitions() -> Value {
    let skin_props = cat_skin_properties_schema();
    let (colors_schema, style_schema) = (coat_tools::colors_schema(), coat_tools::style_schema());
    let coat3d_ids = MODEL_COAT_IDS;
    let mut skin_props = skin_props;
    skin_props["coat3d"] = json!({
        "type": ["string", "null"],
        "enum": coat3d_ids.iter().map(|id| json!(id)).chain([Value::Null]).collect::<Vec<_>>(),
        "description": "Base the skin on this 3D model coat: the cat draws the coat instead of the drawn-skin colours. null makes a coat-based skin a drawn skin again. Another coat drops coat3dColors and coat3dStyle unless the same call sends them."
    });
    skin_props["coat3dColors"] = colors_schema.clone();
    skin_props["coat3dStyle"] = style_schema.clone();
    let mut tools = json!([
        {
            "name": "list_cats",
            "description": "List the user's custom skins, the 14 built-in 3D coats (coats) and what shows on screen: coat3d is a coat id, or 'skin' for the custom skin activeCatId.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }
        },
        {
            "name": "get_cat_schema",
            "description": "Get the full Cat Skin JSON schema — including patterns, faceShape, earShape (incl. folded/floppy/tall), full eye/pupil/heterochromia/nose/mouth/eyebrow/whisker/blush sculpting, spots[], and Tiger / Tibetan Fox / Scottish Fold examples.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }
        },
        {
            "name": "upsert_cat",
            "description": "Save a custom skin with live hot-reload. cat.id naming a custom skin saves over it (merge: true patches only the supplied fields); any other id creates a new custom skin named cat.name or 'Custom' (a taken name gets ' (1)', ' (2)'...). Built-in skins never change. Supports coat colors, pattern, faceShape, earShape, eye/pupil/heterochromia, nose/mouth/eyebrow/whisker/blush sculpting, spots[], or a 3D model coat (coat3d); coat3dColors and coat3dStyle put colours, markings, chest and face patches and dark points over any of them. The result gives status 'saved' or 'created' and the skin's id and name.",
            "inputSchema": {
                "type": "object",
                "required": ["cat"],
                "properties": {
                    "cat": {
                        "type": "object",
                        "required": ["id"],
                        "properties": skin_props
                    },
                    "activate": {
                        "type": "boolean",
                        "default": true,
                        "description": "Immediately show this skin on the desktop cat (default: true)."
                    },
                    "merge": {
                        "type": "boolean",
                        "default": false,
                        "description": "When true and a cat with this ID already exists, merge only the provided fields onto it instead of replacing all fields."
                    }
                }
            }
        },
        {
            "name": "patch_cat",
            "description": "Partially update a skin by ID: only send the fields to change. A custom skin is saved over; a built-in ID saves the patched copy as a new custom skin 'Custom' (or 'Custom (1)'...). On a skin based on a 3D coat, change colours with coat3dColors and patterns with coat3dStyle (drawn-skin colours are refused unless coat3d: null); each replaces the skin's whole object, so send every field to keep (update_settings merges).",
            "inputSchema": {
                "type": "object",
                "required": ["id", "patch"],
                "properties": {
                    "id": { "type": "string", "description": "A custom skin ID from list_cats, or a built-in ID to start a new custom skin from" },
                    "patch": {
                        "type": "object",
                        "description": "Subset of CatSkinConfig fields to update",
                        "properties": skin_props
                    },
                    "activate": {
                        "type": "boolean",
                        "default": true,
                        "description": "Immediately switch to this cat after patching (default: true)."
                    }
                }
            }
        },
        {
            "name": "switch_cat",
            "description": "Show one of the user's custom skins (IDs from list_cats) on the desktop cat. For a built-in look, set update_settings coat3d to one of the 14 coats.",
            "inputSchema": {
                "type": "object",
                "required": ["id"],
                "properties": {
                    "id": { "type": "string", "description": "Custom skin ID to show" }
                }
            }
        },
        {
            "name": "delete_cat",
            "description": "Delete a custom skin. If it was showing, the cat goes back to the tuxedo coat.",
            "inputSchema": {
                "type": "object",
                "required": ["id"],
                "properties": {
                    "id": { "type": "string", "description": "Custom skin ID to delete" }
                }
            }
        },
        {
            "name": "get_settings",
            "description": "Read current CatTyping desktop pet settings (3D coat, or 'skin' with the custom skin in catBreed, hat, neckwear and its colour, name tag, reminders with their ids and times in epoch ms, keyboard, pointer, scale, opacity, bubbles, sounds, always-on-top, click-through lock, fpsCap, language, privacy guard, MCP).",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }
        },
        {
            "name": "update_settings",
            "description": "Update CatTyping desktop pet settings live across Windows and macOS, including the 3D cat (coat3d, coat3dColors, coat3dStyle), what it wears (hat, neckwear, collarColor, nameTagText) and how reminders look. Give only what should change. For the reminders themselves use set_reminder.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "catBreed": { "type": "string", "description": "A custom skin ID (from list_cats) to show; sets coat3d to 'skin'. For a built-in look use coat3d." },
                    "collarColor": { "type": "string", "pattern": "^(red|blue|pink|green|black|grey|#[0-9a-fA-F]{6})$", "description": "Color of the collar or the scarf, and of the tail ribbon: red, blue, pink, green, black, grey, or a hex color #rrggbb." },
                    "neckwear": { "type": "string", "enum": NECKWEAR, "description": "What the cat wears round its neck, in collarColor: none, a collar with a bell, which also carries the name tag, a scarf, or a short cape tied with a bow." },
                    "capePattern": { "type": "string", "enum": CAPE_PATTERNS, "description": "The cape's pattern, seen while neckwear is cape: plain (in collarColor) or a print in its own colors." },
                    "capeHem": { "type": "string", "enum": CAPE_HEMS, "description": "How the cape's lower edge is cut, with any pattern: round, scallop (waves), fringe (tassels), zigzag (pointed teeth) or point (one long point each side of the front)." },
                    "hat": { "type": "string", "enum": hat_choices(), "description": "The cat's hat." },
                    "randomHatDaily": { "type": "boolean", "description": "Another hat by itself every day (default: false)." },
                    "neckwearFollowHat": { "type": "boolean", "description": "The neckwear takes the colour of each new hat (default: false); a collarColor turns it off." },
                    "tailRibbon": { "type": "boolean", "description": "A ribbon wound round the tail and tied in a bow near its tip, in collarColor (default: false)." },
                    "reactToMusic": { "type": "boolean", "description": "The cat moves to music that plays, and with CatTyping+ a music box stands behind its tail (default: true; macOS 14.2 or newer, Windows 10 or newer). Off, the app does not check for music at all." },
                    "musicBoxType": { "type": "string", "enum": MUSIC_BOX_TYPES, "description": "Which music box shows while music plays, with CatTyping+: random (another one each time, default), fish (a wooden box with brass gears and a gold fish that turns), record (a gramophone), radio or boombox." },
                    "nameTagText": { "type": "string", "maxLength": 8, "description": "Cat name engraved on the little fish collar tag (one tag for the cat, whatever coat or skin shows; empty string hides the fish tag)." },
                    "nameTagMaterial": { "type": "string", "enum": ["silver", "gold", "rose", "cobalt", "obsidian", "cream", "crimson"], "description": "Craft finish for the cat's little fish collar name tag (default: silver)." },
                    "scale": { "type": "number", "minimum": 0.2, "maximum": 1.5 },
                    "opacity": { "type": "number", "minimum": 0.2, "maximum": 1.0, "description": "Desktop pet overall opacity from 0.2 (20%) to 1.0 (100%, default)." },
                    "keyboardLayout": { "type": "string", "enum": ["65", "tkl", "108"] },
                    "whiteKeyboard": { "type": "boolean", "description": "White (true) or black (false) keyboard; turns keyboardColorAuto off." },
                    "keyboardColorAuto": { "type": "boolean", "description": "The keyboard takes the coat's fur colour (default: true)." },
                    "trackpadEnabled": { "type": "boolean", "description": "Show a trackpad instead of the mouse; turns pointerAuto off." },
                    "pointerAuto": { "type": "boolean", "description": "macOS: show the mouse or the trackpad, whichever moves the cursor (default: true)." },
                    "catUsesMouse": { "type": "boolean", "description": "The cat's paws use the mouse or trackpad (default: true). Off: it only watches the pointer (scrolling still swipes on the glass)." },
                    "hideInCalls": { "type": "boolean", "description": "While an app uses the microphone, the cat moves to the nearest screen edge and makes no sound (default: false)." },
                    "slackOff": { "type": "boolean", "description": "After slackOffMinutes of unbroken work, for the user or an agent, the cat goes off to play one idle scene at random; input does not end it, petting or clicking the cat does (default: false; needs CatTyping+)." },
                    "slackOffMinutes": { "type": "integer", "minimum": 1, "maximum": 120, "description": "How many minutes of unbroken work (a pause breaks it once the cat has played a whole idle scene, which starts after 20 seconds) before the cat slacks off (default: 3)." },
                    "reverseGlassSwipe": { "type": "boolean", "description": "The paws on the trackpad swipe the other way up and down (default: false)." },
                    "tailKeyMode": { "type": "string", "enum": ["smart", "off"] },
                    "mouseHand": { "type": "string", "enum": ["right", "left", "auto"], "description": "Paw that holds the 3D cat's toy mouse. 'right' (default) puts the mouse on the screen's left; 'auto' faces it toward the middle of the screen." },
                    "showKeyBubbles": { "type": "boolean" },
                    "soundEnabled": { "type": "boolean" },
                    "typingSoundEnabled": { "type": "boolean" },
                    "soundVolume": { "type": "number", "minimum": 0.0, "maximum": 1.0, "description": "Master sound volume from 0.0 (0%) to 1.0 (100%, default)." },
                    "soundMuted": { "type": "boolean", "description": "Mute all CatTyping sounds when true (default: false)." },
                    "expressionHotkeys": { "type": "boolean", "description": "Enable global Alt+Shift+1..6 / 0 expression hotkeys synced to the desktop pet (default: true)." },
                    "pauseHotkey": { "type": "string", "description": "Global shortcut to toggle Pause/Resume listening & hide pet (e.g. 'Alt+Shift+P', 'Ctrl+Alt+P', 'F9', or '' to disable)." },
                    "alwaysOnTop": { "type": "boolean" },
                    "yieldOnFullscreen": { "type": "boolean", "description": "Automatically yield behind fullscreen videos and games while keeping always-on-top over normal and maximized windows (default: false)." },
                    "clickThroughLocked": { "type": "boolean" },
                    "eyeGazeMode": { "type": "string", "enum": ["screen", "window"], "description": "Eye tracking reference: 'screen' (screen-center basis to avoid corner eye-rolling, default) or 'window' (classic pet-window-relative tracking)." },
                    "fpsCap": { "type": "integer", "enum": [0, 30, 60], "description": "Frame rate cap: 60 (default), 30 (eco), or 0 (unlimited: the display's rate)." },
                    "showFps": { "type": "boolean", "description": "A frames-per-second readout over the pet (default: false)." },
                    "reminderBubbleStyle": { "type": "string", "enum": BUBBLE_STYLES, "description": "The reminder bubble: 'ink' (black with a white line, default), 'paper', 'clear', or 'auto' (the line in the cat's accent colour)." },
                    "reminderMeow": { "type": "boolean", "description": "The cat meows when a reminder is due (default: true)." },
                    "agentDoneMeow": { "type": "boolean", "description": "The cat meows when an AI agent finishes a task, instead of the chime (default: false)." },
                    "reminderGraceMinutes": { "type": "integer", "minimum": 0, "maximum": 1440, "description": "A reminder missed while the app was closed or the computer slept still shows if it is at most this many minutes late (default: 15; 0 = never)." },
                    "coat3d": { "type": "string", "enum": coat3d_ids, "description": "The 3D cat's coat (built-in looks)." },
                    "coat3dColors": {
                        "type": "object",
                        "description": "Colours over exactly one coat: { <coat id>: { bodyColor, markingColor, earColor, ... } }. Built-in coats never change: while a custom skin shows (coat3d 'skin') that skin is saved over (the fields merge onto its tweaks when it is based on the same coat, else it becomes this coat with these tweaks); while a built-in coat shows, a new custom skin 'Custom' (or 'Custom (1)'...) based on this coat is created and shown. A field '' goes back to the coat's colour; a coat set to null clears the colours and the layers of the showing custom skin based on it. With coat3d in the same call, coat3dColors decides what shows.",
                        "properties": coat_tools::by_coat(&colors_schema),
                        "additionalProperties": false
                    },
                    "coat3dStyle": {
                        "type": "object",
                        "description": "Coat layers (marking, chest and face patches, dark points, opacities) for exactly one coat: { <coat id>: { marking, chest, ... } }. Saved and shown as coat3dColors is, and may go with it in one call for the same coat. A field null goes back to the coat's own; a coat set to null clears the layers and keeps the colours.",
                        "properties": coat_tools::by_coat(&style_schema),
                        "additionalProperties": false
                    },
                    "language": { "type": "string", "enum": ["auto", "zh-CN", "zh-TW", "en-US", "ja-JP", "ko-KR", "es-ES", "pt-BR", "ru-RU", "de-DE", "vi-VN"] },
                }
            }
        },
        {
            "name": "set_agent_status",
            "description": "Drive CatTyping as an AI Coding Companion: show a floating status bubble above the pet, optionally animate the pet typing code automatically while working, and celebrate or alert when done / waiting / errored.",
            "inputSchema": {
                "type": "object",
                "required": ["status"],
                "properties": {
                    "status": {
                        "type": "string",
                        "enum": ["working", "thinking", "waiting", "done", "error", "idle"],
                        "description": "working = pet auto-types code; thinking = curious head tilt; waiting = awaits user approval; done = happy completion alert; error = grumpy alert; idle = clear status"
                    },
                    "text": { "type": "string", "description": "Short status text shown in the floating pill bubble (<=72 chars), e.g. 'Fixing the login bug…' or 'Build passed!'" },
                    "source": { "type": "string", "description": "Optional agent badge name, e.g. 'Doubao', 'WorkBuddy', 'DeepSeek', 'Codex', 'Qwen', 'Antigravity', 'Claude'" },
                    "session": { "type": "string", "description": "Optional session key for multi-session stacked bubbles (e.g. 'worker-1', project name, or session ID)." },
                    "autoType": { "type": "boolean", "description": "Whether the pet should virtually type on its keyboard (defaults to true for 'working')." },
                    "sound": { "type": "boolean", "description": "Play a gentle chime if sound is enabled (defaults to true for done/waiting/error)." },
                    "ttlMs": { "type": "integer", "minimum": 1000, "maximum": 300000, "description": "Auto-clear timeout in milliseconds." }
                }
            }
        },
        {
            "name": "trigger_action",
            "description": "Trigger a live expression/animation and optional speech bubble on the running desktop pet.",
            "inputSchema": {
                "type": "object",
                "required": ["action"],
                "properties": {
                    "action": {
                        "type": "string",
                        "enum": ["happy", "pet", "angry", "boop", "chin", "dizzy", "sparkle", "stars", "idea", "drowsy", "curious", "sleep", "wake", "tail_pat"],
                        "description": "Expression or animation to play immediately. sparkle, stars, idea and drowsy need CatTyping+."
                    },
                    "text": { "type": "string", "description": "Optional floating bubble message to show with the action." },
                    "source": { "type": "string", "description": "Optional agent badge name." },
                    "session": { "type": "string", "description": "Optional session key for multi-session stacked bubbles." },
                    "sound": { "type": "boolean", "description": "Play a gentle sound if enabled." },
                    "ttlMs": { "type": "integer", "minimum": 1000, "maximum": 60000 }
                }
            }
        }
    ]);
    if let Some(tools) = tools.as_array_mut() {
        tools.extend(reminder_tools());
    }
    tools
}
