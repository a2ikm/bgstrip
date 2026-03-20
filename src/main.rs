use std::collections::VecDeque;
use std::path::PathBuf;

use clap::Parser;
use image::{ImageReader, Rgba, RgbaImage};

#[derive(Parser)]
#[command(about = "Remove background color from a PNG image")]
struct Args {
    /// Input image path
    input: PathBuf,

    /// Output image path
    output: PathBuf,

    /// Color matching tolerance (0-255)
    #[arg(short, long, default_value_t = 10)]
    tolerance: u8,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let img = ImageReader::open(&args.input)?.decode()?;
    let mut img = img.to_rgba8();

    let (width, height) = img.dimensions();
    if width == 0 || height == 0 {
        return Err("Image has zero dimensions".into());
    }

    let bg_pixel = *img.get_pixel(0, 0);
    let bg_color = Rgba([bg_pixel[0], bg_pixel[1], bg_pixel[2], 255]);

    flood_fill_transparent(&mut img, bg_color, args.tolerance);

    img.save(&args.output)?;

    Ok(())
}

fn color_matches(a: &Rgba<u8>, b: &Rgba<u8>, tolerance: u8) -> bool {
    let tol = tolerance as i16;
    (a[0] as i16 - b[0] as i16).abs() <= tol
        && (a[1] as i16 - b[1] as i16).abs() <= tol
        && (a[2] as i16 - b[2] as i16).abs() <= tol
}

fn flood_fill_transparent(img: &mut RgbaImage, bg_color: Rgba<u8>, tolerance: u8) {
    let (width, height) = img.dimensions();
    let transparent = Rgba([0, 0, 0, 0]);

    let mut visited = vec![false; (width * height) as usize];
    let mut queue = VecDeque::new();

    let enqueue = |queue: &mut VecDeque<(u32, u32)>, visited: &mut Vec<bool>, x: u32, y: u32, img: &RgbaImage| {
        let idx = (y * width + x) as usize;
        if !visited[idx] && color_matches(img.get_pixel(x, y), &bg_color, tolerance) {
            visited[idx] = true;
            queue.push_back((x, y));
        }
    };

    // Seed from all four edges
    for x in 0..width {
        enqueue(&mut queue, &mut visited, x, 0, img);
        enqueue(&mut queue, &mut visited, x, height - 1, img);
    }
    for y in 0..height {
        enqueue(&mut queue, &mut visited, 0, y, img);
        enqueue(&mut queue, &mut visited, width - 1, y, img);
    }

    // BFS
    while let Some((x, y)) = queue.pop_front() {
        img.put_pixel(x, y, transparent);

        if x > 0 {
            enqueue(&mut queue, &mut visited, x - 1, y, img);
        }
        if x + 1 < width {
            enqueue(&mut queue, &mut visited, x + 1, y, img);
        }
        if y > 0 {
            enqueue(&mut queue, &mut visited, x, y - 1, img);
        }
        if y + 1 < height {
            enqueue(&mut queue, &mut visited, x, y + 1, img);
        }
    }
}
