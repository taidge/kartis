//! Solid-paint geometry for the explicit PaintedGeometry profile only.
//! Lines/rectangles/circles use actual dimensions; cubic centerlines reuse the
//! bounded dash flattener (0.0001 logical positional tolerance). Existing clip
//! paths retain their separately admitted ClipPath picking error profile.
use glory_style::graphic::{GraphicPoint as P, GraphicStroke, StrokeCap};

use super::*;
use crate::{ChartError, Color, Geometry, InteractionBinding, StrokeDashLimits};

const TOLERANCE: f64 = 0.0001;
const LENGTH_ERROR: f64 = 0.000001;
const MAX_WORK: usize = crate::MAX_DASH_WORK;
const MAX_SEGMENTS: usize = crate::MAX_DASH_COMMANDS;

#[derive(Default)]
struct Budget {
    work: usize,
    segments: usize,
}
impl Budget {
    fn charge(&mut self, work: usize, segments: usize) -> Result<()> {
        self.work = self
            .work
            .checked_add(work)
            .ok_or_else(|| ChartError("paint picking work overflow".into()))?;
        self.segments = self
            .segments
            .checked_add(segments)
            .ok_or_else(|| ChartError("paint picking segment overflow".into()))?;
        ensure(
            self.work <= MAX_WORK && self.segments <= MAX_SEGMENTS,
            "paint picking cumulative budget exceeded",
        )
    }
    fn limits(&self) -> StrokeDashLimits {
        StrokeDashLimits {
            tolerance: TOLERANCE,
            length_error: LENGTH_ERROR,
            max_work: MAX_WORK.saturating_sub(self.work).max(1),
            max_flattened_segments: MAX_SEGMENTS.saturating_sub(self.segments),
            ..Default::default()
        }
    }
    fn stroke_limits(&self, width: f64) -> StrokeDashLimits {
        StrokeDashLimits {
            tolerance: TOLERANCE.min(width / 16.),
            length_error: LENGTH_ERROR.min(width / 16.),
            ..self.limits()
        }
    }
    fn stroke_contours(&mut self, geometry: &Geometry, width: f64) -> Result<Vec<(Vec<P>, bool)>> {
        let result = crate::stroke_dash::picking_contours(geometry, &self.stroke_limits(width))?;
        self.charge(result.work, result.segments)?;
        Ok(result.contours)
    }
    fn contours(&mut self, geometry: &Geometry) -> Result<Vec<(Vec<P>, bool)>> {
        let result = crate::stroke_dash::picking_contours(geometry, &self.limits())?;
        self.charge(result.work, result.segments)?;
        Ok(result.contours)
    }
}
fn union_bounds(a: Option<[f64; 4]>, b: Option<[f64; 4]>) -> Option<[f64; 4]> {
    match (a, b) {
        (Some(a), Some(b)) => Some([
            a[0].min(b[0]),
            a[1].min(b[1]),
            a[2].max(b[2]),
            a[3].max(b[3]),
        ]),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}
fn contour_bounds(contours: &[(Vec<P>, bool)], pad: f64) -> Option<[f64; 4]> {
    let mut bounds: Option<[f64; 4]> = None;
    for (points, _) in contours {
        for p in points {
            bounds = Some(match bounds {
                Some([x0, y0, x1, y1]) => [x0.min(p.x), y0.min(p.y), x1.max(p.x), y1.max(p.y)],
                None => [p.x, p.y, p.x, p.y],
            });
        }
    }
    bounds.map(|[x0, y0, x1, y1]| [x0 - pad, y0 - pad, x1 + pad, y1 + pad])
}
pub(super) fn intersect_bounds(a: Option<[f64; 4]>, b: Option<[f64; 4]>) -> Option<[f64; 4]> {
    let ([ax0, ay0, ax1, ay1], [bx0, by0, bx1, by1]) = (a?, b?);
    let x0 = ax0.max(bx0);
    let y0 = ay0.max(by0);
    let x1 = ax1.min(bx1);
    let y1 = ay1.min(by1);
    (x0 <= x1 && y0 <= y1).then_some([x0, y0, x1, y1])
}
const GRID_DIM: usize = 32;
const GRID_CELLS: usize = GRID_DIM * GRID_DIM;
const GRID_MIN_ENTRIES: usize = 32;
const GRID_LARGE_CELL_THRESHOLD: usize = 64;

pub(super) struct SpatialGrid {
    origin: [f64; 2],
    max: [f64; 2],
    span: [f64; 2],
    offsets: Box<[u32; GRID_CELLS + 1]>,
    items: Vec<u32>,
    large: Vec<u32>,
}

pub(super) struct CandidateIter<'a> {
    cell: &'a [u32],
    large: &'a [u32],
}

impl Iterator for CandidateIter<'_> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        match (self.cell.first(), self.large.first()) {
            (Some(&a), Some(&b)) => {
                if a >= b {
                    self.cell = &self.cell[1..];
                    Some(a as usize)
                } else {
                    self.large = &self.large[1..];
                    Some(b as usize)
                }
            }
            (Some(&a), None) => {
                self.cell = &self.cell[1..];
                Some(a as usize)
            }
            (None, Some(&b)) => {
                self.large = &self.large[1..];
                Some(b as usize)
            }
            (None, None) => None,
        }
    }
}

impl SpatialGrid {
    fn bin(v: f64, origin: f64, span: f64) -> usize {
        if span <= 0. {
            0
        } else {
            (((v - origin) / span) * GRID_DIM as f64)
                .floor()
                .clamp(0., (GRID_DIM - 1) as f64) as usize
        }
    }

    pub(super) fn build(len: usize, bounds_at: impl Fn(usize) -> Option<[f64; 4]>) -> Option<Self> {
        if len < GRID_MIN_ENTRIES {
            return None;
        }
        let mut union: Option<[f64; 4]> = None;
        for idx in 0..len {
            if let Some([x0, y0, x1, y1]) = bounds_at(idx)
                && x0 <= x1
                && y0 <= y1
            {
                union = union_bounds(union, Some([x0, y0, x1, y1]));
            }
        }
        let Some([ux0, uy0, ux1, uy1]) = union else {
            return Some(Self {
                origin: [1., 1.],
                max: [0., 0.],
                span: [0., 0.],
                offsets: Box::new([0; GRID_CELLS + 1]),
                items: Vec::new(),
                large: Vec::new(),
            });
        };
        let span = [ux1 - ux0, uy1 - uy0];
        let mut counts = [0u32; GRID_CELLS];
        let mut large = Vec::new();
        for idx in (0..len).rev() {
            let Some([x0, y0, x1, y1]) = bounds_at(idx) else {
                continue;
            };
            if x0 > x1 || y0 > y1 {
                continue;
            }
            let gx0 = Self::bin(x0, ux0, span[0]);
            let gx1 = Self::bin(x1, ux0, span[0]);
            let gy0 = Self::bin(y0, uy0, span[1]);
            let gy1 = Self::bin(y1, uy0, span[1]);
            if (gx1 - gx0 + 1) * (gy1 - gy0 + 1) > GRID_LARGE_CELL_THRESHOLD {
                large.push(idx as u32);
            } else {
                for gy in gy0..=gy1 {
                    for gx in gx0..=gx1 {
                        counts[gy * GRID_DIM + gx] += 1;
                    }
                }
            }
        }
        let mut offsets = Box::new([0u32; GRID_CELLS + 1]);
        for cell in 0..GRID_CELLS {
            offsets[cell + 1] = offsets[cell] + counts[cell];
        }
        let mut write_pos = [0u32; GRID_CELLS];
        write_pos.copy_from_slice(&offsets[..GRID_CELLS]);
        let mut items = vec![0u32; offsets[GRID_CELLS] as usize];
        for idx in (0..len).rev() {
            let Some([x0, y0, x1, y1]) = bounds_at(idx) else {
                continue;
            };
            if x0 > x1 || y0 > y1 {
                continue;
            }
            let gx0 = Self::bin(x0, ux0, span[0]);
            let gx1 = Self::bin(x1, ux0, span[0]);
            let gy0 = Self::bin(y0, uy0, span[1]);
            let gy1 = Self::bin(y1, uy0, span[1]);
            if (gx1 - gx0 + 1) * (gy1 - gy0 + 1) <= GRID_LARGE_CELL_THRESHOLD {
                for gy in gy0..=gy1 {
                    for gx in gx0..=gx1 {
                        let cell = gy * GRID_DIM + gx;
                        let slot = write_pos[cell] as usize;
                        items[slot] = idx as u32;
                        write_pos[cell] += 1;
                    }
                }
            }
        }
        Some(Self {
            origin: [ux0, uy0],
            max: [ux1, uy1],
            span,
            offsets,
            items,
            large,
        })
    }

    pub(super) fn candidates(&self, x: f64, y: f64) -> CandidateIter<'_> {
        if !x.is_finite()
            || !y.is_finite()
            || x < self.origin[0]
            || x > self.max[0]
            || y < self.origin[1]
            || y > self.max[1]
        {
            return CandidateIter {
                cell: &[],
                large: &[],
            };
        }
        let gx = Self::bin(x, self.origin[0], self.span[0]);
        let gy = Self::bin(y, self.origin[1], self.span[1]);
        let cell = gy * GRID_DIM + gx;
        let start = self.offsets[cell] as usize;
        let end = self.offsets[cell + 1] as usize;
        CandidateIter {
            cell: &self.items[start..end],
            large: &self.large,
        }
    }
}

struct PhysicalInk {
    physical: String,
    owner: Option<String>,
    series: String,
    bounds: Option<[f64; 4]>,
    fill: Option<Shape>,
    stroke: Option<StrokeInk>,
    clip: Option<ClipRect>,
    clip_path: Option<Rc<crate::clip_path::PreparedClipPath>>,
}
enum Shape {
    Rect(ClipRect),
    Circle { center: P, radius: f64 },
    Path(Vec<(Vec<P>, bool)>),
}
impl Shape {
    fn prepare(geometry: &Geometry, budget: &mut Budget) -> Result<Self> {
        budget.charge(1, 0)?;
        Ok(match geometry {
            Geometry::Rect {
                x,
                y,
                width,
                height,
            } => Self::Rect(ClipRect {
                x: *x,
                y: *y,
                width: *width,
                height: *height,
            }),
            Geometry::Circle { x, y, radius } => Self::Circle {
                center: P::new(*x, *y),
                radius: *radius,
            },
            Geometry::Path(_) => Self::Path(budget.contours(geometry)?),
        })
    }
    fn potential(&self) -> bool {
        match self {
            Self::Rect(r) => r.width > 0. && r.height > 0.,
            Self::Circle { radius, .. } => *radius > 0.,
            Self::Path(contours) => contours.iter().any(|(points, _)| noncollinear(points)),
        }
    }
    fn bounds(&self) -> Option<[f64; 4]> {
        match self {
            Self::Rect(r) => {
                (r.width > 0. && r.height > 0.).then_some([r.x, r.y, r.x + r.width, r.y + r.height])
            }
            Self::Circle { center, radius } => (*radius > 0.).then_some([
                center.x - radius,
                center.y - radius,
                center.x + radius,
                center.y + radius,
            ]),
            Self::Path(contours) => contour_bounds(contours, 0.),
        }
    }
    fn contains(&self, p: P) -> bool {
        match self {
            Self::Rect(r) => r.width > 0. && r.height > 0. && r.contains(p.x, p.y),
            Self::Circle { center, radius } => *radius > 0. && distance(p, *center) <= *radius,
            Self::Path(contours) => {
                let mut winding = 0i64;
                for (points, _) in contours {
                    if !noncollinear(points) {
                        continue;
                    }
                    for (a, b) in points
                        .iter()
                        .zip(points.iter().cycle().skip(1))
                        .take(points.len())
                    {
                        let cross = (b.x - a.x) * (p.y - a.y) - (p.x - a.x) * (b.y - a.y);
                        if cross == 0.
                            && p.x >= a.x.min(b.x)
                            && p.x <= a.x.max(b.x)
                            && p.y >= a.y.min(b.y)
                            && p.y <= a.y.max(b.y)
                        {
                            return true;
                        }
                        if a.y <= p.y {
                            if b.y > p.y && cross > 0. {
                                winding += 1;
                            }
                        } else if b.y <= p.y && cross < 0. {
                            winding -= 1;
                        }
                    }
                }
                winding != 0
            }
        }
    }
}
fn noncollinear(points: &[P]) -> bool {
    let Some(a) = points.first() else {
        return false;
    };
    let Some(b) = points.iter().find(|p| *p != a) else {
        return false;
    };
    points
        .iter()
        .any(|c| (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x) != 0.)
}
fn distance(a: P, b: P) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}
fn direction(a: P, b: P) -> [f64; 2] {
    let d = distance(a, b);
    [(b.x - a.x) / d, (b.y - a.y) / d]
}
fn rectangle(p: P, origin: P, t: [f64; 2], lo: f64, hi: f64, half: f64) -> bool {
    let dx = p.x - origin.x;
    let dy = p.y - origin.y;
    let along = dx * t[0] + dy * t[1];
    let across = (-dx * t[1] + dy * t[0]).abs();
    along >= lo && along <= hi && across <= half
}
fn polygon(p: P, points: &[P]) -> bool {
    let mut positive = false;
    let mut negative = false;
    for (a, b) in points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .take(points.len())
    {
        let cross = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        positive |= cross > 0.;
        negative |= cross < 0.;
    }
    positive != negative
}
fn join(a: P, b: P, c: P, half: f64, p: P) -> bool {
    let u = direction(a, b);
    let v = direction(b, c);
    let cross = u[0] * v[1] - u[1] * v[0];
    if cross == 0. {
        return false;
    }
    let side = if cross > 0. { -1. } else { 1. };
    let n = [-u[1] * side, u[0] * side];
    let m = [-v[1] * side, v[0] * side];
    let left = P::new(b.x + n[0] * half, b.y + n[1] * half);
    let right = P::new(b.x + m[0] * half, b.y + m[1] * half);
    let denominator = 1. + (u[0] * v[0] + u[1] * v[1]).clamp(-1., 1.);
    if denominator > 0. && (2. / denominator).sqrt() <= 4. {
        let tip = P::new(
            b.x + (n[0] + m[0]) * half / denominator,
            b.y + (n[1] + m[1]) * half / denominator,
        );
        polygon(p, &[b, left, tip, right])
    } else {
        polygon(p, &[b, left, right])
    }
}
fn run_hit(points: &[P], closed: bool, width: f64, cap: StrokeCap, p: P) -> bool {
    let points = if closed && points.len() > 1 && points.first() == points.last() {
        &points[..points.len() - 1]
    } else {
        points
    };
    let Some(first) = points.first().copied() else {
        return false;
    };
    let half = width / 2.;
    if points.len() == 1 {
        return !closed
            && match cap {
                StrokeCap::Butt => false,
                StrokeCap::Round => distance(p, first) <= half,
                StrokeCap::Square => (p.x - first.x).abs() <= half && (p.y - first.y).abs() <= half,
            };
    }
    for pair in points.windows(2) {
        if rectangle(
            p,
            pair[0],
            direction(pair[0], pair[1]),
            0.,
            distance(pair[0], pair[1]),
            half,
        ) {
            return true;
        }
    }
    let last = points.len() - 1;
    if closed
        && rectangle(
            p,
            points[last],
            direction(points[last], first),
            0.,
            distance(points[last], first),
            half,
        )
    {
        return true;
    }
    for triple in points.windows(3) {
        if join(triple[0], triple[1], triple[2], half, p) {
            return true;
        }
    }
    if closed {
        return join(points[last - 1], points[last], first, half, p)
            || join(points[last], first, points[1], half, p);
    }
    match cap {
        StrokeCap::Butt => false,
        StrokeCap::Round => distance(p, first) <= half || distance(p, points[last]) <= half,
        StrokeCap::Square => {
            rectangle(p, first, direction(first, points[1]), -half, 0., half)
                || rectangle(
                    p,
                    points[last],
                    direction(points[last - 1], points[last]),
                    0.,
                    half,
                    half,
                )
        }
    }
}
fn clean_contours(mut contours: Vec<(Vec<P>, bool)>) -> Vec<(Vec<P>, bool)> {
    for (points, _) in &mut contours {
        points.dedup();
    }
    contours
}
enum StrokeInk {
    Circle {
        center: P,
        radius: f64,
        width: f64,
    },
    Runs {
        contours: Vec<(Vec<P>, bool)>,
        stroke: GraphicStroke,
        dots: Vec<Shape>,
    },
}
impl StrokeInk {
    fn prepare(mark: &Mark, budget: &mut Budget) -> Result<Self> {
        let stroke = mark.stroke.expect("admitted positive solid stroke");
        if let Some(dash) = &mark.stroke_dash
            && !dash.normalized()?.segments.is_empty()
        {
            let dashed = crate::dash_geometry_detailed(
                &mark.geometry,
                dash,
                &budget.stroke_limits(stroke.width),
            )?;
            budget.charge(dashed.work, dashed.flattened_segments)?;
            let contours =
                clean_contours(budget.stroke_contours(&dashed.stroke_geometry(), stroke.width)?);
            let mut dots = Vec::new();
            for dot in &dashed.dots {
                let shape = Shape::prepare(
                    &crate::dash_dot_geometry(dot, stroke.width, stroke.cap)?,
                    budget,
                )?;
                if shape.potential() {
                    dots.push(shape);
                }
            }
            return Ok(Self::Runs {
                contours,
                stroke,
                dots,
            });
        }
        if let Geometry::Circle { x, y, radius } = mark.geometry
            && radius > 0.
        {
            budget.charge(1, 0)?;
            return Ok(Self::Circle {
                center: P::new(x, y),
                radius,
                width: stroke.width,
            });
        }
        Ok(Self::Runs {
            contours: clean_contours(budget.stroke_contours(&mark.geometry, stroke.width)?),
            stroke,
            dots: vec![],
        })
    }
    fn potential(&self) -> bool {
        match self {
            Self::Circle { radius, width, .. } => *radius > 0. && *width > 0.,
            Self::Runs {
                contours,
                stroke,
                dots,
            } => {
                !dots.is_empty()
                    || contours.iter().any(|(points, closed)| {
                        points.windows(2).any(|p| p[0] != p[1])
                            || (!closed && points.len() == 1 && stroke.cap != StrokeCap::Butt)
                    })
            }
        }
    }
    fn bounds(&self) -> Option<[f64; 4]> {
        match self {
            Self::Circle {
                center,
                radius,
                width,
            } => {
                let outer = radius + width / 2.;
                Some([
                    center.x - outer,
                    center.y - outer,
                    center.x + outer,
                    center.y + outer,
                ])
            }
            Self::Runs {
                contours,
                stroke,
                dots,
            } => {
                // Miter joins are bounded at 4 * half = 2 * stroke.width.
                let pad = 2. * stroke.width + 1.;
                let mut bounds = contour_bounds(contours, pad);
                for dot in dots {
                    bounds = union_bounds(bounds, dot.bounds());
                }
                bounds
            }
        }
    }
    fn contains(&self, p: P) -> bool {
        match self {
            Self::Circle {
                center,
                radius,
                width,
            } => (distance(p, *center) - radius).abs() <= width / 2.,
            Self::Runs {
                contours,
                stroke,
                dots,
            } => {
                dots.iter().any(|d| d.contains(p))
                    || contours.iter().any(|(points, closed)| {
                        run_hit(points, *closed, stroke.width, stroke.cap, p)
                    })
            }
        }
    }
}
pub(super) struct PreparedPainted {
    entries: Vec<PhysicalInk>,
    owners: BTreeSet<String>,
    grid: Option<SpatialGrid>,
}
impl PreparedPainted {
    pub(super) fn prepare(
        scene: &Scene,
        binding: &InteractionBinding,
        excluded: &BTreeSet<String>,
    ) -> Result<Self> {
        Self::prepare_order(scene, binding, excluded, None)
    }
    pub(super) fn prepare_projected(
        scene: &Scene,
        binding: &InteractionBinding,
        excluded: &BTreeSet<String>,
        indices: &[usize],
    ) -> Result<Self> {
        Self::prepare_order(scene, binding, excluded, Some(indices))
    }
    fn prepare_order(
        scene: &Scene,
        binding: &InteractionBinding,
        excluded: &BTreeSet<String>,
        indices: Option<&[usize]>,
    ) -> Result<Self> {
        let sites: BTreeSet<_> = binding.sites.iter().map(|s| s.mark_id.as_str()).collect();
        let mut budget = Budget::default();
        let mut entries = Vec::new();
        let mut owners = BTreeSet::new();
        let mut cached_clip: Option<(
            crate::ClipPath,
            Rc<crate::clip_path::PreparedClipPath>,
            crate::ClipPickingStats,
        )> = None;
        let groups = scene.mark_group_opacities();
        let originals = if let Some(indices) = indices {
            ensure(
                indices.len() <= 200_000,
                "source paint reference budget exceeded",
            )?;
            indices
                .iter()
                .map(|i| {
                    scene.marks.get(*i).ok_or_else(|| {
                        ChartError("source paint projection references a missing Mark".into())
                    })
                })
                .collect::<Result<Vec<_>>>()?
        } else {
            scene.paint_marks().collect()
        };
        for original in originals {
            let owner = if sites.contains(original.id.as_str()) {
                Some(&original.id)
            } else if let Some(owner) = binding.ink_owners.get(&original.id) {
                Some(owner)
            } else if indices.is_some() {
                None
            } else {
                continue;
            };
            ensure(
                original.fill_paint.is_none(),
                "PaintedGeometry currently requires solid eligible fills",
            )?;
            if original.opacity * groups.get(&original.id).copied().unwrap_or(1.) <= 0. {
                continue;
            }
            if original.clip.is_some() {
                budget.charge(1, 0)?;
            }
            let prepared_clip = if let Some(clip) = &original.clip_path {
                let (prepared, stats) = match &cached_clip {
                    Some((prev, prepared, stats)) if prev == clip.as_ref() => {
                        (Rc::clone(prepared), *stats)
                    }
                    _ => {
                        let (prepared, stats) = clip.prepare_picking()?;
                        let rc = Rc::new(prepared);
                        cached_clip = Some(((**clip).clone(), Rc::clone(&rc), stats));
                        (rc, stats)
                    }
                };
                budget.charge(stats.work, stats.flattened_segments)?;
                Some(prepared)
            } else {
                None
            };
            let normalized = crate::render::paint_mark(original)?;
            let mark = normalized.as_ref();
            let fill = if mark.fill.is_some_and(|Color(_, _, _, a)| a > 0) {
                let shape = Shape::prepare(&mark.geometry, &mut budget)?;
                shape.potential().then_some(shape)
            } else {
                None
            };
            let stroke = if mark.stroke.is_some_and(|s| s.color.3 > 0 && s.width > 0.) {
                let stroke = StrokeInk::prepare(mark, &mut budget)?;
                stroke.potential().then_some(stroke)
            } else {
                None
            };
            if fill.is_none() && stroke.is_none() {
                continue;
            }
            // Logical eligibility describes the authored business frame;
            // replacing physical ink does not retire its source datum.
            if let Some(owner) = owner {
                owners.insert(owner.clone());
            }
            // Admit the entire authored profile and budget above, even when
            // its physical ink is replaced. Only the hit projection changes.
            if excluded.contains(&original.id) {
                continue;
            }
            let mut bounds = union_bounds(
                fill.as_ref().and_then(Shape::bounds),
                stroke.as_ref().and_then(StrokeInk::bounds),
            )
            .and_then(|[x0, y0, x1, y1]| match mark.clip {
                Some(c) => intersect_bounds(
                    Some([x0, y0, x1, y1]),
                    (c.width > 0. && c.height > 0.).then_some([
                        c.x,
                        c.y,
                        c.x + c.width,
                        c.y + c.height,
                    ]),
                ),
                None => Some([x0, y0, x1, y1]),
            });
            if let Some(clip) = &prepared_clip {
                bounds = intersect_bounds(bounds, clip.bounds());
            }
            entries.push(PhysicalInk {
                physical: mark.id.clone(),
                owner: owner.cloned(),
                series: mark.series.clone(),
                bounds,
                fill,
                stroke,
                clip: mark.clip,
                clip_path: prepared_clip,
            });
        }
        let grid = SpatialGrid::build(entries.len(), |idx| entries[idx].bounds);
        Ok(Self {
            entries,
            owners,
            grid,
        })
    }
    pub(super) fn has_owner(&self, id: &str) -> bool {
        self.owners.contains(id)
    }
    #[cfg(all(feature = "web", target_arch = "wasm32"))]
    pub(super) fn ink_ids(&self, hidden: &BTreeSet<String>) -> BTreeSet<String> {
        self.entries
            .iter()
            .filter(|e| !hidden.contains(&e.series))
            .map(|e| e.physical.clone())
            .collect()
    }
    pub(super) fn hit(&self, point: (f64, f64), hidden: &BTreeSet<String>) -> Option<(&str, &str)> {
        self.target(point, hidden)
            .and_then(|e| e.owner.as_deref().map(|owner| (e.physical.as_str(), owner)))
    }
    #[cfg(all(feature = "web", target_arch = "wasm32"))]
    pub(super) fn physical_target(
        &self,
        point: (f64, f64),
        hidden: &BTreeSet<String>,
    ) -> Option<&str> {
        self.target(point, hidden).map(|e| e.physical.as_str())
    }
    fn target(&self, point: (f64, f64), hidden: &BTreeSet<String>) -> Option<&PhysicalInk> {
        let p = P::new(point.0, point.1);
        let matches = |e: &PhysicalInk| {
            !hidden.contains(&e.series)
                && e.bounds.is_some_and(|[x0, y0, x1, y1]| {
                    p.x >= x0 && p.x <= x1 && p.y >= y0 && p.y <= y1
                })
                && e.clip
                    .is_none_or(|c| c.width > 0. && c.height > 0. && c.contains(p.x, p.y))
                && e.clip_path.as_ref().is_none_or(|c| c.contains(p.x, p.y))
                && (e.fill.as_ref().is_some_and(|s| s.contains(p))
                    || e.stroke.as_ref().is_some_and(|s| s.contains(p)))
        };
        if let Some(grid) = &self.grid {
            grid.candidates(p.x, p.y)
                .map(|idx| &self.entries[idx])
                .find(|e| matches(e))
        } else {
            self.entries.iter().rev().find(|e| matches(e))
        }
    }
}

#[cfg(test)]
mod tests {
    use glory_style::graphic::PathCommand;

    use super::*;
    use crate::{ClipPath, ClipRule};

    #[test]
    fn spatial_grid_preserves_paint_order_across_small_and_large_entries() {
        let mut bounds = Vec::new();
        // Mix 48 small localized boxes and interleaved full-canvas backdrops.
        for i in 0..48usize {
            if i % 15 == 5 {
                bounds.push(Some([0., 0., 640., 480.]));
            } else {
                let x = (i % 8) as f64 * 70. + 10.;
                let y = (i / 8) as f64 * 70. + 10.;
                bounds.push(Some([x, y, x + 45., y + 45.]));
            }
        }
        let grid = SpatialGrid::build(bounds.len(), |idx| bounds[idx]).expect("grid enabled");
        for gx in (0..=640).step_by(23) {
            for gy in (0..=480).step_by(29) {
                let (px, py) = (gx as f64, gy as f64);
                let expected: Vec<usize> = (0..bounds.len())
                    .rev()
                    .filter(|&idx| {
                        bounds[idx].is_some_and(|[x0, y0, x1, y1]| {
                            px >= x0 && px <= x1 && py >= y0 && py <= y1
                        })
                    })
                    .collect();
                let actual: Vec<usize> = grid
                    .candidates(px, py)
                    .filter(|&idx| {
                        bounds[idx].is_some_and(|[x0, y0, x1, y1]| {
                            px >= x0 && px <= x1 && py >= y0 && py <= y1
                        })
                    })
                    .collect();
                assert_eq!(actual, expected, "mismatch at ({px}, {py})");
            }
        }
    }

    #[test]
    fn prepared_clip_path_matches_cubic_mask_picking() {
        for rule in [ClipRule::NonZero, ClipRule::EvenOdd] {
            let clip = ClipPath {
                geometry: Geometry::Path(vec![
                    PathCommand::Move(P::new(20., 80.)),
                    PathCommand::Cubic {
                        first: P::new(20., 10.),
                        second: P::new(140., 10.),
                        end: P::new(140., 80.),
                    },
                    PathCommand::Cubic {
                        first: P::new(140., 150.),
                        second: P::new(20., 150.),
                        end: P::new(20., 80.),
                    },
                    PathCommand::Close,
                ]),
                rule,
            };
            let (prepared, _) = clip.prepare_picking().expect("valid cubic clip");
            for ix in (0..=160).step_by(7) {
                for iy in (0..=160).step_by(7) {
                    let (x, y) = (ix as f64 + 0.25, iy as f64 + 0.25);
                    assert_eq!(
                        prepared.contains(x, y),
                        clip.contains(x, y),
                        "clip parity mismatch at ({x}, {y}) for {rule:?}"
                    );
                }
            }
        }
    }
}
