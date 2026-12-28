# paranoid-sandbox

The confinement of programs that read what strangers wrote. Mainsheet's session owns this repository and works on it; it has none of
its own. Other projects ask there for changes.

- `docs/design.md` has the hazards, their controls and the reasons. Update it in the commit that changes one.
- No dependencies. `unsafe` only where `tools/structure` counts it.
- Nothing is allowed for one program that the others do not need: what is allowed here is allowed to every attacker.
- The gate is `./check`; a new check or behaviour worth protecting gets a planted bug.
- A change to what is public says "Breaks:" in its commit. Mainsheet uses all of it.
