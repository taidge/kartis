//! Renderer-independent coordinate conversions between host pixels and Scene space.
use crate::{ChartError, Result, Scene};

/// Map CSS pointer coordinates into the scene, independent of devicePixelRatio.
pub fn pointer_coordinates(
    scene: &Scene,
    client: (f64, f64),
    bounds: (f64, f64, f64, f64),
) -> Result<(f64, f64)> {
    let (left, top, width, height) = bounds;
    if ![left, top, width, height, client.0, client.1]
        .iter()
        .all(|v| v.is_finite())
        || width <= 0.
        || height <= 0.
    {
        return Err(ChartError("invalid pointer bounds".into()));
    }
    let point = (
        (client.0 - left) * scene.width / width,
        (client.1 - top) * scene.height / height,
    );
    if !point.0.is_finite()
        || !point.1.is_finite()
        || !scene.width.is_finite()
        || !scene.height.is_finite()
        || scene.width <= 0.
        || scene.height <= 0.
    {
        return Err(ChartError(
            "pointer coordinate overflow or invalid scene dimensions".into(),
        ));
    }
    Ok(point)
}
