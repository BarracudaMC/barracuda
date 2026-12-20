//! Simplex/Perlin noise for terrain generation.
//! Pure Rust, no external noise crate dependency.

/// Simple 2D noise value in [-1.0, 1.0].
pub fn noise2d(x: f64, z: f64) -> f64 {
    // Hash-based gradient noise (simplified simplex-like).
    let xi = x.floor() as i32;
    let zi = z.floor() as i32;
    let xf = x - xi as f64;
    let zf = z - zi as f64;

    // Fade curve.
    let u = xf * xf * xf * (xf * (xf * 6.0 - 15.0) + 10.0);
    let v = zf * zf * zf * (zf * (zf * 6.0 - 15.0) + 10.0);

    // Gradient hashes for 4 corners.
    let g00 = gradient_hash(xi, zi);
    let g10 = gradient_hash(xi + 1, zi);
    let g01 = gradient_hash(xi, zi + 1);
    let g11 = gradient_hash(xi + 1, zi + 1);

    let n00 = g00.0 * xf + g00.1 * zf;
    let n10 = g10.0 * (xf - 1.0) + g10.1 * zf;
    let n01 = g01.0 * xf + g01.1 * (zf - 1.0);
    let n11 = g11.0 * (xf - 1.0) + g11.1 * (zf - 1.0);

    let x1 = lerp(n00, n10, u);
    let x2 = lerp(n01, n11, u);
    let result = lerp(x1, x2, v);

    result.clamp(-1.0, 1.0)
}

/// Simple 3D noise value in [-1.0, 1.0].
pub fn noise3d(x: f64, y: f64, z: f64) -> f64 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let zi = z.floor() as i32;
    let xf = x - xi as f64;
    let yf = y - yi as f64;
    let zf = z - zi as f64;

    let u = xf * xf * xf * (xf * (xf * 6.0 - 15.0) + 10.0);
    let v = yf * yf * yf * (yf * (yf * 6.0 - 15.0) + 10.0);
    let w = zf * zf * zf * (zf * (zf * 6.0 - 15.0) + 10.0);

    let g000 = gradient_hash3(xi, yi, zi);
    let g100 = gradient_hash3(xi + 1, yi, zi);
    let g010 = gradient_hash3(xi, yi + 1, zi);
    let g110 = gradient_hash3(xi + 1, yi + 1, zi);
    let g001 = gradient_hash3(xi, yi, zi + 1);
    let g101 = gradient_hash3(xi + 1, yi, zi + 1);
    let g011 = gradient_hash3(xi, yi + 1, zi + 1);
    let g111 = gradient_hash3(xi + 1, yi + 1, zi + 1);

    let n000 = g000.0 * xf + g000.1 * yf + g000.2 * zf;
    let n100 = g100.0 * (xf - 1.0) + g100.1 * yf + g100.2 * zf;
    let n010 = g010.0 * xf + g010.1 * (yf - 1.0) + g010.2 * zf;
    let n110 = g110.0 * (xf - 1.0) + g110.1 * (yf - 1.0) + g110.2 * zf;
    let n001 = g001.0 * xf + g001.1 * yf + g001.2 * (zf - 1.0);
    let n101 = g101.0 * (xf - 1.0) + g101.1 * yf + g101.2 * (zf - 1.0);
    let n011 = g011.0 * xf + g011.1 * (yf - 1.0) + g011.2 * (zf - 1.0);
    let n111 = g111.0 * (xf - 1.0) + g111.1 * (yf - 1.0) + g111.2 * (zf - 1.0);

    let x1 = lerp(lerp(n000, n100, u), lerp(n010, n110, u), v);
    let x2 = lerp(lerp(n001, n101, u), lerp(n011, n111, u), v);
    lerp(x1, x2, w).clamp(-1.0, 1.0)
}

/// Fractal Brownian Motion (fBm) noise for terrain layering.
pub fn fbm(x: f64, z: f64, octaves: u32, persistence: f64, lacunarity: f64) -> f64 {
    let mut total = 0.0;
    let mut frequency = 1.0;
    let mut amplitude = 1.0;
    let mut max_value = 0.0;

    for _ in 0..octaves {
        total += noise2d(x * frequency, z * frequency) * amplitude;
        max_value += amplitude;
        amplitude *= persistence;
        frequency *= lacunarity;
    }

    total / max_value
}

/// Gradient hash: returns a pseudo-random 2D unit vector.
fn gradient_hash(x: i32, z: i32) -> (f64, f64) {
    let mut h = x.wrapping_mul(31) ^ z.wrapping_mul(17);
    h = h.wrapping_mul(61);
    h ^= h >> 16;
    h = h.wrapping_mul(9);
    h ^= h >> 4;
    let angle = (h as f64 / i32::MAX as f64) * std::f64::consts::TAU;
    (angle.cos(), angle.sin())
}

/// Gradient hash 3D: returns a pseudo-random 3D unit vector.
fn gradient_hash3(x: i32, y: i32, z: i32) -> (f64, f64, f64) {
    let mut h = x.wrapping_mul(31) ^ y.wrapping_mul(17) ^ z.wrapping_mul(13);
    h = h.wrapping_mul(61);
    h ^= h >> 16;
    h = h.wrapping_mul(9);
    h ^= h >> 4;
    let angle1 = (h as f64 / i32::MAX as f64) * std::f64::consts::TAU;
    let angle2 = ((h >> 8) as f64 / i32::MAX as f64) * std::f64::consts::TAU;
    (
        angle1.cos() * angle2.sin(),
        angle1.sin() * angle2.sin(),
        angle2.cos(),
    )
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_is_deterministic() {
        assert_eq!(noise2d(10.0, 20.0), noise2d(10.0, 20.0));
        assert_eq!(noise3d(1.0, 2.0, 3.0), noise3d(1.0, 2.0, 3.0));
    }

    #[test]
    fn noise_in_range() {
        for x in -100..100 {
            for z in -100..100 {
                let n = noise2d(x as f64, z as f64);
                assert!(n >= -1.0 && n <= 1.0, "noise2d out of range at {}, {}", x, z);
            }
        }
        for x in -50..50 {
            for y in -50..50 {
                for z in -50..50 {
                    let n = noise3d(x as f64, y as f64, z as f64);
                    assert!(n >= -1.0 && n <= 1.0, "noise3d out of range");
                }
            }
        }
    }

    #[test]
    fn fbm_in_range() {
        let n = fbm(10.5, 20.5, 4, 0.5, 2.0);
        assert!(n >= -1.0 && n <= 1.0);
    }

    #[test]
    fn noise_is_continuous() {
        // Adjacent values should not differ wildly.
        let n1 = noise2d(10.0, 10.0);
        let n2 = noise2d(10.001, 10.0);
        assert!((n1 - n2).abs() < 0.5);
    }
}
