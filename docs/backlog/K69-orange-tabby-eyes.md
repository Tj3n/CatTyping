# K69: Orange tabby's pale green eyes

Status: done (2026-12-15)

Effort: small

## Problem

In 3D the orange tabby's eyes were a strong green. The user tried amber and copper, found neither suited the orange fur, and sent a photo of an orange cat with pale green eyes

## Work

The model's `orange` coat (`coats.rs`, the swatch in `modelCoats.ts`) and the built-in Orange Tabby skin (`cats.rs`) have one flat pale green, `#b9c47e`, the user's pick of six taken from the photo (no gradient). `eyes_3d` in cat-core, which turned that skin's eyes green in 3D only, is gone. "Orange and white" keeps its green eyes

The parity tests against the old JS cat (`parity_model`, `parity_behaviour`, `parity_canvas`, `parity_nametag`) had recorded the green eyes; they, their fixtures (37 MB) and the model getters only they used are gone (the user's call: the JS version is no longer the reference)
