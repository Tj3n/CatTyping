//! The skin format as the MCP tool `get_cat_schema` describes it.

use cat_core::looks::CoatLayers;

pub fn cat_schema_guide() -> serde_json::Value {
    serde_json::json!({
        "description": "CatTyping Custom Cat Skin Schema. Pass any JSON to upsert_cat (with activate: true) or partially modify an existing custom skin with patch_cat — hot-reloads live!",
        "coat3d": "Optional: a 3D model coat id (one of the update_settings coat3d values). The skin then draws that coat instead of the drawn-skin fields; coat3d: null makes it a drawn skin again. Another coat3d drops the skin's coat3dColors and coat3dStyle unless the same call sends them.",
        "coat3dColors": "Colours over any skin, '#rrggbb' each: bodyColor (the fur), markingColor, patchAColor and patchBColor (tortie, calico; A is also a rosette's middle), patchesColor (chest and face patches), pointsColor (dark parts), earColor, innerEarColor, leftEyeColor, rightEyeColor, eyeColor (both), upperArmColor, armColor (lower arm), pawColor, tailColor, accentColor (keys and mouse).",
        "coat3dStyle": {
            "about": "Layers over any skin, which mix freely; a field left out is as the coat has it.",
            "marking": CoatLayers::MARKINGS,
            "chest": CoatLayers::CHESTS,
            "face": CoatLayers::FACES,
            "points": "true = dark face, ears, lower legs and tail, as on a siamese",
            "armMarking": "true = the marking on the arms too",
            "markingOpacity, patchesOpacity, pointsOpacity": "0.05..1, default 1; 0.8 to 0.96 blends a layer into the fur"
        },
        "patterns": {
            "solid": "Single coat color (e.g., British Shorthair blue, white Persian, golden chinchilla, black cat, capybara)",
            "bicolor": "Ragdoll / bicolor inverted-V face mask (uses maskColor, foreheadBridgeColor, flankColor)",
            "tuxedo": "Dark hood & back with clean light chin/chest bib and mittens (uses furColor + bellyBibColor + pawColor)",
            "tabby": "Forehead M stripes, cheek stripes, back/flank stripes, and ringed tail (uses furColor + stripeColor + bellyBibColor + tailStripes: true)",
            "calico": "Creamy white base with asymmetric warm orange & dark espresso patches (uses furColor + maskColor + calicoPatchColor)",
            "siamese": "Creamy body with dark seal/chocolate face mask, dark ears, dark paws, dark tail, sapphire eyes"
        },
        "contourOptions": {
            "faceShape": {
                "values": ["round", "square", "wide", "fox", "oval"],
                "guide": "round = classic chubby cat; square = boxy Tibetan fox; wide = bold broad tiger/bear/lion cheeks; fox = sleek tapered fox chin; oval = taller bunny/capybara face"
            },
            "headWidth": "Horizontal head width multiplier (0.78..1.32, default 1.0)",
            "jawSquareness": "Jaw/cheek angularity (0.0..1.0; 0.85..0.95 creates a crisp square face)",
            "earShape": {
                "values": ["cat", "round", "tall", "small", "wide", "folded", "floppy"],
                "guide": "cat = pointed cat ears; round = tiger/panda/bear round ears; tall = fox/bunny tall ears; small = Tibetan fox compact ears; wide = fennec flared ears; folded = Scottish Fold bent ears; floppy = lop-bunny hanging ears"
            },
            "earScale": "Ear size multiplier (0.55..1.55, default 1.0)",
            "earSpacing": "Horizontal ear spread multiplier (0.70..1.35, default 1.0)",
            "earTilt": "Extra outward ear tilt in radians (-0.45 upright .. +0.65 outward/droopy, default 0.0)",
            "bodyChubbiness": "Torso fullness multiplier (0.80..1.25, default 1.0)"
        },
        "facialFeatureOptions": {
            "eyeScale": "Overall eye size multiplier (0.55..1.45, default 1.0)",
            "eyeAspect": "Eye height/width ratio (0.60 sleek narrow almond .. 1.40 big tall round eyes, default 1.0)",
            "eyeSpacing": "Horizontal eye distance multiplier (0.72 close-set .. 1.35 wide-set, default 1.0)",
            "eyeOffsetY": "Vertical eye placement (-1.0 higher on forehead .. +1.0 lower cute baby face, default 0.0)",
            "eyeTilt": "Outer eye corner slant in radians (-0.50 droopy gentle eyes .. +0.50 upturned fox eyes, default 0.0)",
            "eyeSquint": "Resting upper-eyelid droop (0.0..0.75; e.g. 0.50 for Tibetan fox deadpan gaze)",
            "pupilShape": {
                "values": ["oval", "round", "slit", "dot", "star"],
                "guide": "oval = classic cat oval; round = big anime pupil; slit = sharp vertical cat slit; dot = tiny kawaii bead/button eyes (hamster/minimalist); star = sparkling 4-point star pupil"
            },
            "pupilScale": "Pupil size multiplier (0.40..1.45, default 1.0)",
            "heterochromia": "Set rightEyeColorTop (and optional rightEyeColorBottom) differently from eyeColorTop/eyeColorBottom for odd-eyed cats!",
            "noseShape": {
                "values": ["cat", "round", "wide", "small", "none"],
                "guide": "cat = inverted triangle; round = bear button nose; wide = tiger/capybara snout; small = tiny cute dot; none = hide nose"
            },
            "noseScale": "Nose size multiplier (0.50..1.80, default 1.0)",
            "noseOffsetY": "Vertical nose placement (-1.0 higher .. +1.0 lower, default 0.0)",
            "mouthShape": {
                "values": ["w", "smile", "flat", "open", "blep", "none"],
                "guide": "w = classic :3 cat mouth; smile = cheerful curved U smile; flat = deadpan straight line; open = tiny surprised o; blep = :3 with tiny sticking-out pink tongue; none = hide mouth"
            },
            "mouthScale": "Mouth size/width multiplier (0.55..1.70, default 1.0)",
            "mouthOffsetY": "Vertical mouth placement (-1.0 higher .. +1.0 lower, default 0.0)",
            "whiskerLength": "Whisker length multiplier (0.0 hides whiskers .. 1.60 long whiskers, default 1.0)",
            "eyebrowStyle": {
                "values": ["none", "soft", "thick", "angry", "worried"],
                "guide": "none = hidden; soft = thin arched brows; thick = adorable bold oval brows; angry = fierce slanted brows; worried = sympathetic upturned-inner brows"
            },
            "eyebrowColor": "Optional eyebrow CSS color",
            "blushAlways": "true keeps soft rosy cheeks permanently visible even when not being petted",
            "blushScale": "Blush size multiplier (0.50..1.60, default 1.0)"
        },
        "spotsGuide": {
            "units": "For 'head' and 'body': x and y are normalized (-1.0..1.0; +x right, +y down). For 'leftArm'/'rightArm': x is 0.0..1.0 shoulder-to-paw. IMPORTANT: rx and ry are in 2D canvas pixels (recommended 6..42; e.g. 14 is a medium spot, 28 is a big patch).",
            "tip": "Every skin you write is saved as a custom skin; built-in skins never change (upsert_cat or patch_cat with a built-in ID saves a new custom copy named 'Custom', 'Custom (1)'...). Use your own IDs (e.g. 'bengal-tiger'); a custom ID that already exists is saved over."
        },
        "examples": {
            "bengalTiger": {
                "id": "bengal-tiger",
                "name": "Little Tiger",
                "emoji": "🐯",
                "pattern": "tabby",
                "faceShape": "wide",
                "headWidth": 1.16,
                "jawSquareness": 0.42,
                "earShape": "round",
                "earScale": 0.92,
                "eyeSquint": 0.16,
                "bodyChubbiness": 1.12,
                "furColor": "#f49235",
                "furSecondaryColor": "#df7820",
                "outlineColor": "#4c2c12",
                "bellyBibColor": "#fff7ea",
                "stripeColor": "#231a16",
                "earOuterColor": "#231a16",
                "earInnerColor": "#f4c8b4",
                "tailColor": "#eb882c",
                "tailTipColor": "#231a16",
                "tailStripes": true,
                "eyeColorTop": "#c97a10",
                "eyeColorBottom": "#ffdf6b",
                "eyeCatchlight": true,
                "noseColor": "#e87884",
                "blushColor": "#f596a2",
                "armColor": "#f49235",
                "pawColor": "#fff7ea",
                "accentColor": "#ff9e2c",
                "accentSideColor": "#c4620a",
                "spots": [
                    { "part": "head", "x": 0.0, "y": -0.58, "rx": 18, "ry": 5, "color": "#231a16", "opacity": 0.9 },
                    { "part": "head", "x": -0.68, "y": 0.12, "rx": 14, "ry": 12, "color": "#fff7ea", "opacity": 0.95 },
                    { "part": "head", "x": 0.68, "y": 0.12, "rx": 14, "ry": 12, "color": "#fff7ea", "opacity": 0.95 }
                ]
            },
            "tibetanFox": {
                "id": "tibetan-fox",
                "name": "Calm Tibetan Fox",
                "emoji": "🦊",
                "pattern": "solid",
                "faceShape": "square",
                "headWidth": 1.22,
                "jawSquareness": 0.94,
                "earShape": "small",
                "earScale": 0.76,
                "eyeSquint": 0.50,
                "bodyChubbiness": 1.04,
                "furColor": "#c9a67d",
                "furSecondaryColor": "#a88966",
                "outlineColor": "#4e4032",
                "bellyBibColor": "#efe9de",
                "earOuterColor": "#a3825c",
                "earTipColor": "#63503b",
                "earInnerColor": "#dfd3c3",
                "tailColor": "#b89670",
                "tailTipColor": "#f4f1ea",
                "tailFluffy": true,
                "eyeColorTop": "#7c6742",
                "eyeColorBottom": "#cdb278",
                "eyeCatchlight": false,
                "noseColor": "#2c2420",
                "mouthColor": "#4d3e34",
                "whiskerColor": "rgba(78, 64, 50, 0.5)",
                "armColor": "#b8956e",
                "pawColor": "#ede6da",
                "accentColor": "#d9a86c",
                "accentSideColor": "#9a6d38",
                "spots": [
                    { "part": "head", "x": 0.0, "y": 0.44, "rx": 34, "ry": 15, "color": "#f2ece2", "opacity": 0.94 },
                    { "part": "head", "x": -0.74, "y": 0.20, "rx": 16, "ry": 18, "color": "#ded3c4", "opacity": 0.72 },
                    { "part": "head", "x": 0.74, "y": 0.20, "rx": 16, "ry": 18, "color": "#ded3c4", "opacity": 0.72 }
                ]
            },
            "myCalico": {
                "id": "my-calico",
                "name": "Custom Calico",
                "emoji": "🌸",
                "pattern": "calico",
                "furColor": "#fcfaf5",
                "outlineColor": "#4f4640",
                "maskColor": "#ea9446",
                "calicoPatchColor": "#3c3634",
                "earOuterColor": "#3c3634",
                "earInnerColor": "#f2bfc4",
                "tailColor": "#3c3634",
                "tailTipColor": "#ea9446",
                "eyeColorTop": "#5a8f3d",
                "eyeColorBottom": "#c9e87c",
                "eyeCatchlight": true,
                "noseColor": "#ef95a2",
                "blushColor": "#f498a8",
                "pawColor": "#fcfaf5",
                "accentColor": "#ffa6c1",
                "accentSideColor": "#cc6c8b"
            },
            "scottishFoldOddEye": {
                "id": "scottish-fold-odd-eye",
                "name": "Odd-eyed Fold",
                "emoji": "🤍",
                "pattern": "solid",
                "faceShape": "round",
                "headWidth": 1.10,
                "earShape": "folded",
                "earScale": 0.92,
                "eyeScale": 1.20,
                "eyeAspect": 1.08,
                "eyeOffsetY": 0.16,
                "pupilShape": "round",
                "pupilScale": 1.08,
                "furColor": "#fcfaf5",
                "outlineColor": "#5c544e",
                "earInnerColor": "#f4c8d0",
                "eyeColorTop": "#2c7be5",
                "eyeColorBottom": "#8ad4ff",
                "rightEyeColorTop": "#d9921c",
                "rightEyeColorBottom": "#ffe066",
                "eyeCatchlight": true,
                "noseShape": "small",
                "noseColor": "#f498a8",
                "mouthShape": "blep",
                "mouthColor": "#5c4d4a",
                "blushColor": "#f7a0b2",
                "blushAlways": true,
                "blushScale": 1.15,
                "accentColor": "#8ad4ff",
                "accentSideColor": "#4690d8"
            }
        }
    })
}
