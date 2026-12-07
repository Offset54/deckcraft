# 013: Coated FOGRA39 is the PDF/X-4 output intent

> **Decided:** 2026-12-07 by the owner ("go with all as recommended", on [the pre-Phase 8 questions](pre-phase-8-questions.md)) · **Status:** applied (`NOTICE`) · **Closes:** pre-Phase 8 item 9, [Phase 6 report](../reports/phase-6.md) §5.4

## Decision

PDF/X-4 export keeps **craft-cms's Coated FOGRA39** profile as its CMYK output intent.

## Why

craft-libs generates the profile (`crates/cms/tests/fogra39.rs`) and releases it as **CC0-1.0** (craft-libs `ATTRIBUTION.md:13`). It is fitted to Fogra's FOGRA39 characterisation data. Fogra's terms allow free use and say the name implies no endorsement (craft-libs `ATTRIBUTION.md:19`). SlideCraft ships only the generated profile. It is already listed in our `ATTRIBUTION.md`.

## What changed

`NOTICE` now says the profile is fitted to Fogra's FOGRA39 data, and that "FOGRA39" names the printing condition only, with no certification, approval or endorsement by Fogra.
