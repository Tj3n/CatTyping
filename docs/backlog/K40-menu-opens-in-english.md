# K40: Menu opens in English

Status: done (local, 2026-12-04)

Effort: small

## Problem

Opening the menu sometimes showed Chinese for a moment before the English text came in

## Work

The static text in `menu.html` and `index.html` (data-i18n elements, titles, placeholders, aria labels) is now the en-US text, with `lang="en-US"`; other languages still swap in at load
