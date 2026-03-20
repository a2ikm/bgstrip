# bgstrip

A CLI tool that removes background color from PNG images by making it transparent.

## How it works

1. Samples the pixel at (0, 0) as the background color
2. Runs BFS (breadth-first search) inward from all four edges
3. Replaces contiguous background-colored pixels with transparent (alpha = 0)
4. Pixels of the same color that are not reachable from the edges are left untouched

## Usage

```
cargo run -- <input.png> <output.png>
```

### Options

- `-t`, `--tolerance <0-255>` — Color matching tolerance per channel (default: 10)

```
cargo run -- -t 20 input.png output.png
```

## License

[CC0 1.0 Universal](LICENSE)
