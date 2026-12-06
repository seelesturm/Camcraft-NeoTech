## #5907 - The 3D finishing stepover uses the exact cusp law

**Decided.** `scallop_stepover(r, tol)` (crate `camcraft-motion`,
`finishing3d/validate.rs`) returns the exact stepover
`s = 2·sqrt(tol·(2r − tol))`. The small-cusp form `sqrt(8·r·tol)` is gone.
Each caller keeps its `cos α` (`m_z`) factor. The function stays total:

- `tol >= r` gives `2r`, the ball diameter. At `tol = r` the exact law is
  `2r`. Past it, the formula falls again and has no meaning (the balls do
  not meet), so the value clamps. `scallop_ceiling` refuses such a
  tolerance before a generator runs.
- A non-finite or non-positive `r` or `tol` gives `0.0`, as before.
- The result is never NaN.

The tolerance refusal of `scallop_ceiling` stays at `tol >= r/2`. Its
message now says that the cusp is half the ball tall. The old message said
that the stepover is a full ball diameter, which is not true for the exact
law (the step at `r/2` is `sqrt(3)·r`).

**Why.** The cusp of two ball passes `s` apart on a flat floor is
`h = r − sqrt(r² − (s/2)²)`. Solved for `h = tol`, this gives the exact law.
The small-cusp form drops the `tol²` term. It is always the larger step, so
the cusp that it leaves is always above the tolerance:

| tol / r | cusp of the old step / tol | new step / old step |
|---|---|---|
| 0.01 | 1.005 | 0.9975 |
| 0.10 | 1.056 | 0.9747 |
| 0.25 | 1.170 | 0.9354 |

The user states a cusp height. The output must keep to it. A finer step
costs only run time; a taller cusp breaks the stated promise.

**The `r/2` bound stays.** The exact law reaches `2r` only at `tol = r`.
The bound could move to `r`. That loosens a refusal: tolerances from `r/2`
to `r` that are refused today would generate. A cusp half the ball tall is
no finishing promise, and a looser refusal is for the maintainer to decide.
So the stricter reading stays. `a_tolerance_at_or_past_half_the_radius_is_refused_by_name`
pins the bound and the exact step at `r/2`.

**Knock-on.** The Z ladder (`ladder::rungs`) uses the same function, so the
slope-aware rungs below the 45° ceiling get smaller by the same factor. The
ceiling `scallop_stepdown = 2·sqrt(r·tol)` is not changed. Before, the
slope rung on 45° ground was equal to the ceiling, so the ceiling wrote it.
Now the rung is just under the ceiling there and writes the step itself
(1.0866 mm in place of 1.0954 mm for `r = 3`, `tol = 0.1`). Thus 45° ground
also keeps its cusp at `tol`. The test
`the_ladder_reads_the_slope_and_keeps_the_45_degree_law_as_its_ceiling`
now pins the cone's walk at the exact rung of its facet slope. The rotor test
`rotary_flow/rotor.rs` now reads the function, not a local `sqrt(8 r tol)`
literal; its pass count does not change (8). The 3D finishing page
(`crates/ui/src/egui_app/mill3d_page.rs`) had a second copy of the
small-cusp law: the seed of a stated stepover on the reference R3 ball. It
now uses the exact law, with the tolerance clamped to `(0, r]`, so a seeded
stated value agrees with Auto. The seven `finish3d_*.cl`
goldens were regenerated with `WRITE_GOLDEN=1`.

**Dropped.**

- Keep the approximation and document it. Rejected: the cusp is then
  above the stated tolerance for each tolerance, by 17 % at `tol = r/4`. A
  documented error is still an error in the output.
- Move the tolerance bound to `r`. Rejected: it loosens a refusal (see
  above).
- Change `scallop_stepdown` too. Out of scope for this issue; it is the
  ladder's ceiling, and the rungs below it now use the exact law.

**Cost to change.** One function body. Each 3D finishing pattern that uses
the automatic stepover posts new G-code with a little more passes, and the
`finish3d_*` goldens change again.
