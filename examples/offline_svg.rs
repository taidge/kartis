//! Run with `cargo run --no-default-features --example offline_svg > chart.svg`.
use kartis::{BarOptions, BarSeries, ChartConfig, Result, bar, render};

fn main() -> Result<()> {
    let categories = ["April", "May", "June"].map(String::from);
    let orders = BarSeries::new("Orders", vec![Some(18.), Some(25.), Some(23.)]);
    let scene = bar(
        &ChartConfig::default(),
        &categories,
        &[orders],
        &BarOptions::default(),
    )?;
    println!("{}", render::to_svg(&scene)?);
    Ok(())
}
