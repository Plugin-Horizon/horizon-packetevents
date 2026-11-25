//! packetevents' `Vector3d` (and `Vector3f`/`Vector3i` as far as the wrappers use them): three
//! components with the small arithmetic of the original.

use super::codec::{Reader, Result, Writer};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector3d {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vector3d {
    pub const ZERO: Vector3d = Vector3d { x: 0.0, y: 0.0, z: 0.0 };

    pub fn new(x: f64, y: f64, z: f64) -> Vector3d {
        Vector3d { x, y, z }
    }
    pub fn zero() -> Vector3d {
        Vector3d::ZERO
    }
    pub fn add(self, o: Vector3d) -> Vector3d {
        Vector3d::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn subtract(self, o: Vector3d) -> Vector3d {
        Vector3d::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn multiply(self, f: f64) -> Vector3d {
        Vector3d::new(self.x * f, self.y * f, self.z * f)
    }
    pub fn dot(self, o: Vector3d) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn length_squared(self) -> f64 {
        self.dot(self)
    }
    pub fn length(self) -> f64 {
        self.length_squared().sqrt()
    }
    pub fn distance(self, o: Vector3d) -> f64 {
        self.subtract(o).length()
    }
    /// The unit vector; the zero vector stays zero.
    pub fn normalize(self) -> Vector3d {
        let l = self.length();
        if l == 0.0 { self } else { self.multiply(1.0 / l) }
    }
    pub fn read(r: &mut Reader) -> Result<Vector3d> {
        Ok(Vector3d::new(r.f64()?, r.f64()?, r.f64()?))
    }
    pub fn write(self, w: &mut Writer) {
        w.f64(self.x);
        w.f64(self.y);
        w.f64(self.z);
    }
}

impl From<[f64; 3]> for Vector3d {
    fn from(v: [f64; 3]) -> Vector3d {
        Vector3d::new(v[0], v[1], v[2])
    }
}

impl From<Vector3d> for [f64; 3] {
    fn from(v: Vector3d) -> [f64; 3] {
        [v.x, v.y, v.z]
    }
}
