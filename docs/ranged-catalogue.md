# Ranged catalogue, closed integration milestone

Baseline: Sparkshaft source commit `f2a9ed8`. This is not a public release or a claim that the full expansion is complete.

- 30 original models (IDs 0–29) and eight Wave A models (30–37) were already in the baseline.
- This change adds 112 playable ranged models (38–149), with one behavioral fixture for each model.
- The [TSV](ranged-catalogue.tsv) records the exact depth and source. An available seeded case is *not* a guaranteed reward in a random run. Each new ID was observed as actual deterministic loot under an ordinary valid seed, then acquired through the F interaction. The eight specified Wave C field refills plus two refills each from Waves E through O are guaranteed in the named cleared rooms when the physical refill is eligible and a compatible slot is vacant.
- Every new model is also available via the physical seeded workshop after its associated depth gate; the QA fixture makes all 112 by entering the catalogue through the normal controls, and round-trips the resulting ID through the production save codec.
- Phase and other generic modules still work for existing models. Specific new positional conditions remain bounded by cover, and module perks cannot silently bypass the line-of-sight conditions that define them.
- Wave E adds eight reflected-signal tools, Wave F adds eight event-bound counterplay tools, Wave G adds eight positional/resource-trade tools, Wave H adds eight physically interactive workshop instruments, Wave I adds eight manually timed or trajectory-reactive tools, Wave J adds eight counterpressure instruments, Wave K adds eight motion and equipment relay instruments, Wave L adds eight spatial geometry weapons, Wave M adds eight hitbox, counter-aim and terrain weapons, Wave N adds eight commitment and equipment-response instruments, and Wave O adds eight threshold and artifact-response tools. This stage is separate from the closed B–D checkpoint, and neither stage is a public release.
