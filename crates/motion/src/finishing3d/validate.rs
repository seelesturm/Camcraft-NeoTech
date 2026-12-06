//! Split from `finishing3d/params.rs` for the 400-line law; validation
//! and spacing laws only.
//!
//! Provenance: standard ball-end cusp geometry; no vendor material consulted.

use crate::geometry::Triangle;
use crate::machining2d::GenError;

use super::params::Finish3DParams;

/// The stepdown the scallop law prescribes: cusp height
/// `Δz²/(8 r cos²α) ≤ tol` for `α ≤ 45°` gives `Δz = 2√(r·tol)`.
/// This is the ladder's CEILING (M13.9): `ladder::levels` reads the
/// part's own slopes and tightens below it on ground shallower than
/// 45°, never above it. Non-finite or non-positive inputs collapse to
/// 0.0, which the caller's level law turns into a clean refusal.
#[must_use]
pub fn scallop_stepdown(r: f64, tol: f64) -> f64 {
    if !(r.is_finite() && tol.is_finite()) || r <= 0.0 || tol <= 0.0 {
        return 0.0;
    }
    2.0 * (r * tol).sqrt()
}

/// The raster stepover the same scallop law prescribes sideways (#5907).
/// Two ball paths of radius `r` that are `w` apart leave the exact cusp
/// `h = r − √(r² − (w/2)²)`; solved for `h = tol` this gives
/// `w = 2·√(tol·(2r − tol))`. The small-cusp form `√(8·r·tol)` drops the
/// `tol²` term, is always the larger step, and leaves a cusp above `tol`.
/// On a facet tilted `α` from horizontal the tangent centers are
/// `s·sec α` apart, so `s = w·cos α`: the caller multiplies by the
/// model's smallest shallow `m_z` - one law, the tilt's worst case.
/// Total: a tolerance at or past `r` clamps to the ball diameter `2r`
/// (the balls only touch; `scallop_ceiling` refuses such a tolerance
/// first), and non-positive or non-finite inputs collapse to 0.0 like
/// the stepdown's. The result is never NaN.
#[must_use]
pub fn scallop_stepover(r: f64, tol: f64) -> f64 {
    if !(r.is_finite() && tol.is_finite()) || r <= 0.0 || tol <= 0.0 {
        return 0.0;
    }
    if tol >= r {
        return 2.0 * r;
    }
    2.0 * (tol * (2.0 * r - tol)).sqrt()
}

/// The scallop law's reach ceiling (M13.9, #37): the spacing at which
/// the cusp formula `h = r − √(r² − (s/2)²)` stops describing a cusp.
/// At `s = 2r` the two balls only touch and `h = r`; past it they never
/// meet and the strip between them is uncut ground, not a scallop. So
/// a stated `stepover` or `steep_stepover` at or past the ball
/// diameter is refused by name, never generated into a path whose
/// verdict would read a "cusp" a full radius tall. A tolerance at or
/// past half the ball radius is refused too (#5907 keeps this bound):
/// there the exact auto law `2·√(tol·(2r − tol))` is already `√3·r`
/// apart, a cusp of half the ball - such a "tolerance" is no finishing
/// promise. The exact law reaches `2r` only at `tol = r`; the bound
/// stays at `r/2` so no tolerance that was refused before now passes.
/// Inputs below the ceiling are untouched: no clamp, no rounding.
pub(super) fn scallop_ceiling(p: &Finish3DParams) -> Result<(), GenError> {
    let d = p.tool_diameter;
    for (name, s) in [("stepover", p.stepover), ("steep stepover", p.steep_stepover)] {
        if let Some(s) = s
            && s >= d
        {
            return Err(GenError::Invalid(format!(
                "3D finish {name} {s} mm reaches the scallop ceiling: passes a ball diameter ({d} mm) apart leave uncut ground, not a cusp"
            )));
        }
    }
    if p.tolerance >= d / 4.0 {
        return Err(GenError::Invalid(format!(
            "3D finish tolerance {} mm reaches the scallop ceiling: at half the ball radius ({} mm) the cusp is half the ball tall, not a finish",
            p.tolerance,
            d / 4.0
        )));
    }
    Ok(())
}

/// The chord budget the fitted lines and arcs ride, mm (#4627). A
/// stated `chord_tolerance` is the largest fit error a fitted line or
/// arc may leave against the model, the 2D tolerance's grammar - but
/// never coarser than the quarter-cusp envelope: the return is
/// `min(stated, tolerance * 0.25)` (#5073), so no caller - the ring
/// fits, the shadow march, the raster, the polar family, morph, drape
/// or flow - can ride a stated chord past the cap the ring arc fit
/// and the march's chord bisection have always taken. A stated FINER
/// chord takes effect: the cap only ceilings, it never coarsens.
/// Absent - every file before #4627 and every op at Auto - rides the
/// cusp height's own split of today: a quarter of it, so the emitted
/// moves do not move. A non-finite or non-positive stated value loses
/// to the derived one here; `validate` refuses it by name first, this
/// is the belt.
#[must_use]
pub fn chord_budget(p: &Finish3DParams) -> f64 {
    let stated = match p.chord_tolerance {
        Some(c) if c.is_finite() && c > 0.0 => c,
        _ => p.tolerance * 0.25,
    };
    stated.min(p.tolerance * 0.25)
}

/// The adaptive march's refinement floor, mm: `delta0/4096` by its
/// own right (the quarter-chord bisection has to stop SOMEWHERE),
/// raised - never lowered - by an explicit `min_step`. A NaN floor
/// loses to the auto floor by `f64::max`'s own law, so a nonsense
/// number can never freeze the march; an over-tall floor simply
/// turns refinement off, which is legal coarse ground.
#[must_use]
pub(super) fn refinement_floor(delta0: f64, min_step: Option<f64>) -> f64 {
    let auto = delta0 / 4096.0;
    match min_step {
        Some(s) => auto.max(s),
        None => auto,
    }
}

/// Unit directions of the convex scan. The count follows the
/// disk-chord law: the scan's worst miss is a disk sagitta at most
/// `r(1 − cos(π/N))`, held under `tol/2` (the other half of the
/// budget belongs to the stepdown scallop).
pub(super) fn dirs(r: f64, tol: f64) -> Vec<(f64, f64)> {
    let want = std::f64::consts::PI * (2.0 * r / tol).sqrt();
    let n = (want.ceil() as usize).clamp(128, 16384);
    (0..n)
        .map(|k| {
            let a = std::f64::consts::TAU * k as f64 / n as f64;
            (a.cos(), a.sin())
        })
        .collect()
}

/// The shared numeric gate every 3D finish reads before touching
/// geometry. Messages say "3D finish", not one strategy's name - the
/// check belongs to both.
pub(super) fn validate(p: &Finish3DParams, facets: &[Triangle]) -> Result<(), GenError> {
    if !(p.tool_diameter.is_finite()
        && p.tool_diameter > 0.0
        && p.tolerance.is_finite()
        && p.tolerance > 0.0
        && p.feed.is_finite()
        && p.feed > 0.0
        && p.plunge_feed.is_finite()
        && p.plunge_feed > 0.0
        && p.clearance_z.is_finite()
        && p.top_z.is_finite()
        && p.bottom_z.is_finite()
        && p.stepover.is_none_or(|s| s.is_finite() && s > 0.0)
        && p.steep_stepover.is_none_or(|s| s.is_finite() && s > 0.0)
        // #4627: the stated chord tolerance is its own number, so it
        // carries its own finite-positive check; absent rides the
        // cusp height's quarter split and needs none.
        && p.chord_tolerance.is_none_or(|c| c.is_finite() && c > 0.0)
        && p.pencil_reference.is_none_or(|d| d.is_finite() && d > 0.0)
        && p.retract_z.is_none_or(|rz| rz.is_finite())
        && p.min_step.is_none_or(|s| s.is_finite() && s > 0.0)
        // The ramp angle is refused OUTSIDE (0, 90) even while
        // `ramp` is off - an unreachable promise is not an inert
        // number, it is a lie waiting for the checkbox.
        && (0.0..90.0).contains(&p.ramp_angle))
    {
        return Err(GenError::Invalid(
            "3D finish needs finite positive tool, tolerance, feeds, heights and surface-finish numbers".into(),
        ));
    }
    scallop_ceiling(p)?;
    if facets.is_empty() {
        return Err(GenError::Empty("model has no facets".into()));
    }
    for f in facets {
        if !(f.a.is_finite() && f.b.is_finite() && f.c.is_finite()) {
            return Err(GenError::Invalid("model has a non-finite facet".into()));
        }
    }
    Ok(())
}
