use godot::prelude::*;

mod sim;
use sim::{Mundo, AMP, RAIO};

struct SimExt;

#[gdextension]
unsafe impl ExtensionLibrary for SimExt {}

fn v3(a: [f32; 3]) -> Vector3 {
    Vector3::new(a[0], a[1], a[2])
}

/// Classe exposta ao Godot: toda a lógica pesada fica em Rust.
#[derive(GodotClass)]
#[class(init)]
struct SimMundo {
    m: Mundo,
}

#[godot_api]
impl SimMundo {
    #[func]
    fn iniciar(&mut self, seed: i64) {
        let lim = self.m.limite;
        self.m = Mundo::novo(seed);
        self.m.limite = lim;
    }

    #[func]
    fn avancar(&mut self, dt: f64) {
        self.m.avancar(dt);
    }

    #[func]
    fn get_param(&self, i: i32) -> f32 {
        self.m.get_param(i)
    }

    #[func]
    fn set_param(&mut self, i: i32, v: f32) {
        self.m.set_param(i, v);
    }

    /// 0 idade, 1 temperatura, 2 água, 3 habitabilidade, 4 vegetação, 5 versão visual, 6 população
    #[func]
    fn get_estado(&self, i: i32) -> f64 {
        match i {
            0 => self.m.idade,
            1 => self.m.temp as f64,
            2 => self.m.agua as f64,
            3 => self.m.habit as f64,
            4 => self.m.veg as f64,
            5 => self.m.versao as f64,
            _ => self.m.ents.len() as f64,
        }
    }

    #[func]
    fn status(&self) -> GString {
        GString::from(self.m.status().as_str())
    }

    #[func]
    fn raio(&self) -> f32 {
        RAIO
    }

    #[func]
    fn nivel_mar_raio(&self) -> f32 {
        RAIO + self.m.nivel_mar() * AMP
    }

    #[func]
    fn set_limite(&mut self, n: i32) {
        self.m.limite = (n.max(50) as usize).min(sim::CAP);
    }

    #[func]
    fn chunk_centro(&self, face: i32, cx: i32, cy: i32) -> Vector3 {
        v3(sim::chunk_centro(face, cx, cy))
    }

    #[func]
    fn gerar_chunk(&mut self, face: i32, cx: i32, cy: i32) {
        self.m.gerar_chunk(face, cx, cy);
    }

    #[func]
    fn chunk_verts(&self) -> PackedVector3Array {
        let v: Vec<Vector3> = self.m.cv.iter().map(|p| v3(*p)).collect();
        PackedVector3Array::from(v.as_slice())
    }

    #[func]
    fn chunk_normais(&self) -> PackedVector3Array {
        let v: Vec<Vector3> = self.m.cn.iter().map(|p| v3(*p)).collect();
        PackedVector3Array::from(v.as_slice())
    }

    #[func]
    fn chunk_cores(&self) -> PackedColorArray {
        let v: Vec<Color> = self
            .m
            .cc
            .iter()
            .map(|c| Color::from_rgb(c[0], c[1], c[2]))
            .collect();
        PackedColorArray::from(v.as_slice())
    }

    #[func]
    fn chunk_indices(&self) -> PackedInt32Array {
        PackedInt32Array::from(self.m.ci.as_slice())
    }

    /// 0 ok, 1 limite de população, 2 local inválido para o tipo
    #[func]
    fn semear(&mut self, dir: Vector3, tipo: i32) -> i32 {
        self.m.semear([dir.x, dir.y, dir.z], tipo)
    }

    #[func]
    fn num_entidades(&self) -> i32 {
        self.m.ents.len() as i32
    }

    /// Buffer pronto para MultiMesh.buffer (transform 3D + cor, 16 floats por instância)
    #[func]
    fn render_entidades(&self) -> PackedFloat32Array {
        let (buf, _n) = self.m.render_buffer();
        PackedFloat32Array::from(buf.as_slice())
    }

    #[func]
    fn exportar(&self) -> PackedFloat32Array {
        let v = self.m.exportar();
        PackedFloat32Array::from(v.as_slice())
    }

    #[func]
    fn importar(&mut self, seed: i64, dados: PackedFloat32Array) -> bool {
        self.m.importar(seed, dados.as_slice())
    }
}
