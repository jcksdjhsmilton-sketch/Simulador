//! Gerador xorshift64* determinístico por seed.

#[derive(Clone)]
pub struct Rng(pub u64);

impl Rng {
    pub fn novo(s: u64) -> Rng {
        let mut r = Rng((s ^ 0x9E37_79B9_7F4A_7C15).wrapping_mul(0xBF58_476D_1CE4_E5B9) | 1);
        for _ in 0..4 {
            r.u64();
        }
        r
    }

    pub fn u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// uniforme em [0, 1)
    pub fn f(&mut self) -> f32 {
        ((self.u64() >> 40) as f32) / 16_777_216.0
    }

    pub fn r(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }

    /// aproximadamente normal (média 0, desvio 1)
    pub fn n(&mut self) -> f32 {
        let a = self.f();
        let b = self.f();
        let c = self.f();
        let d = self.f();
        (a + b + c + d - 2.0) * 1.732
    }

    /// inteiro em [0, n)
    pub fn i(&mut self, n: usize) -> usize {
        (self.u64() % (n.max(1) as u64)) as usize
    }

    /// direção aleatória na esfera unitária
    pub fn dir(&mut self) -> [f32; 3] {
        let x = self.n();
        let y = self.n();
        let z = self.n();
        let l = (x * x + y * y + z * z).sqrt();
        if l < 1e-6 {
            [0.0, 1.0, 0.0]
        } else {
            [x / l, y / l, z / l]
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn uniforme_e_determinista() {
        let mut a = Rng::novo(9);
        let mut b = Rng::novo(9);
        let mut soma = 0.0f32;
        for _ in 0..2000 {
            let x = a.f();
            assert!((0.0..1.0).contains(&x));
            assert_eq!(x, b.f());
            soma += x;
        }
        let media = soma / 2000.0;
        assert!(media > 0.45 && media < 0.55, "media={}", media);
        for _ in 0..100 {
            assert!(a.i(7) < 7);
            let d = a.dir();
            let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            assert!((l - 1.0).abs() < 1e-3);
        }
    }
}
