use bullseye::input::tokens::lex;

use plotters::{
    backend::SVGBackend,
    chart::ChartBuilder,
    coord::combinators::IntoLogRange,
    drawing::IntoDrawingArea,
    element::Circle,
    series::LineSeries,
    style::{BLUE, Color, WHITE},
};

// Small deterministic RNG, so runs are reproducible
struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len() as u64) as usize]
    }
}

// Repeated entries are more frequent
const WORDS: &[&str] = &[
    "x",
    "i",
    "a",
    "id",
    "len",
    "value",
    "value",
    "result",
    "index",
    "parser",
    "new_val",
    "call_param",
    "current_token",
];

fn generate(target: usize, rng: &mut Rng) -> String {
    let mut src = String::new();
    while src.len() < target {
        let indent = "    ".repeat(1 + rng.below(3) as usize);
        let (a, b, c) = (rng.pick(WORDS), rng.pick(WORDS), rng.pick(WORDS));
        let line = match rng.below(10) {
            0..=2 => format!("{a} = {b}.{c}({a});"),
            3..=4 => format!("{a} = {b};"),
            5 => format!("return new {a}({b});"),
            6 => format!("if {a} && {b} {{ yield {c}; }}"),
            7 => format!("{a}::{b}({c})?;"),
            8 => format!("// update the {a} before using {b}"),
            _ => String::new(), // blank line
        };
        src.push_str(&indent);
        src.push_str(&line);
        src.push('\n');
    }
    src
}

#[test]
#[ignore]
fn lex_token_plot_main() -> Result<(), Box<dyn std::error::Error>> {
    let mut rng = Rng(0x2545F4914F6CDD1D);
    let points: Vec<(f64, f64)> = (0..=16)
        .map(|i| {
            let target = (100.0 * 10f64.powf(i as f64 / 4.0)) as usize;
            let src = generate(target, &mut rng);
            let tokens = lex(&src).0.len();
            println!("{} bytes, {} tokens", src.len(), tokens);
            (src.len() as f64, tokens as f64)
        })
        .collect();

    let root = SVGBackend::new("tokens.svg", (900, 600)).into_drawing_area();
    root.fill(&WHITE)?;

    let mut chart = ChartBuilder::on(&root)
        .caption("Input size vs tokens", ("sans-serif", 24))
        .margin(20)
        .x_label_area_size(50)
        .y_label_area_size(70)
        .build_cartesian_2d((50f64..2e6).log_scale(), (10f64..1e6).log_scale())?;

    chart
        .configure_mesh()
        .x_desc("bytes")
        .y_desc("tokens")
        .draw()?;
    chart.draw_series(LineSeries::new(points.clone(), &BLUE))?;
    chart.draw_series(points.iter().map(|&p| Circle::new(p, 4, BLUE.filled())))?;
    root.present()?;
    Ok(())
}
