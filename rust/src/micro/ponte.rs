//! Ponte com o Godot: expõe o mundo microscópico como classe da DLL.
use super::*;

#[derive(GodotClass)]
#[class(init)]
pub struct MicroSim {
    m: MicroMundo,
}

#[godot_api]
impl MicroSim {
    #[func]
    fn iniciar(&mut self, seed: i64) {
        self.m = MicroMundo::novo(seed as u64);
    }

    #[func]
    fn tamanho(&self) -> Vector2 {
        Vector2::new(LARG, ALT)
    }

    /// segundos de simulação (já multiplicados pela velocidade do jogo)
    #[func]
    fn avancar(&mut self, dt: f32) {
        self.m.avancar(dt);
    }

    #[func]
    fn set_amb(&mut self, temp: f32, mutacao: f32) {
        self.m.temp = temp;
        self.m.mutacao = mutacao;
    }

    /// colônias que viraram animal (2) ou planta (3) desde a última chamada
    #[func]
    fn tomar_promocoes(&mut self) -> PackedInt32Array {
        let v: Vec<i32> = self.m.promocoes.drain(..).map(|t| t as i32).collect();
        PackedInt32Array::from(v.as_slice())
    }

    /// meio líquido do mundo (0 água, 1 ácido sulfúrico, 2 amônia, 3 metano, 4 salmoura)
    #[func]
    fn set_meio(&mut self, meio: i32) {
        let m = (meio.max(0) as usize % N_MEIO) as u8;
        self.m.meio = m;
        for c in self.m.cel.iter_mut() {
            if c.n_mut == 0 {
                c.meio = m;
            }
        }
    }

    #[func]
    fn render_mol(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> PackedFloat32Array {
        PackedFloat32Array::from(self.m.render_mol(x0, y0, x1, y1).as_slice())
    }

    #[func]
    fn render_cel(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> PackedFloat32Array {
        PackedFloat32Array::from(self.m.render_cel_v2(x0, y0, x1, y1).as_slice())
    }

    /// organelas e peças dentro das células
    #[func]
    fn render_org(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> PackedFloat32Array {
        PackedFloat32Array::from(self.m.render_org(x0, y0, x1, y1).as_slice())
    }

    #[func]
    fn render_int(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> PackedFloat32Array {
        PackedFloat32Array::from(self.m.render_int(x0, y0, x1, y1).as_slice())
    }

    #[func]
    fn criar_molecula(&mut self, x: f32, y: f32, tipo: i32) {
        self.m.criar_molecula(x, y, tipo);
    }

    #[func]
    fn criar_celula(&mut self, x: f32, y: f32) -> bool {
        self.m.criar_celula(x, y)
    }

    #[func]
    fn remover(&mut self, x: f32, y: f32, r: f32) -> i32 {
        self.m.remover(x, y, r)
    }

    /// id da célula sob o ponto, ou -1
    #[func]
    fn escolher(&self, x: f32, y: f32) -> i64 {
        match self.m.escolher(x, y) {
            Some(id) => id as i64,
            None => -1,
        }
    }

    #[func]
    fn info(&self, id: i64) -> GString {
        GString::from(self.m.info(id as u32).as_str())
    }

    /// (x, y, raio); raio negativo = célula não existe mais
    #[func]
    fn pos_celula(&self, id: i64) -> Vector3 {
        match self.m.achar(id as u32) {
            Some(c) => Vector3::new(c.x, c.y, c.raio()),
            None => Vector3::new(0.0, 0.0, -1.0),
        }
    }

    // ----- menu da célula -----
    #[func]
    fn nomes_org(&self) -> PackedStringArray {
        let v: Vec<GString> = NOMES_ORG.iter().map(|s| GString::from(*s)).collect();
        PackedStringArray::from(v.as_slice())
    }

    #[func]
    fn nomes_tracos(&self) -> PackedStringArray {
        let v: Vec<GString> = TRACOS.iter().map(|t| GString::from(t.nome)).collect();
        PackedStringArray::from(v.as_slice())
    }

    /// quantos passos cada lista grande tem
    #[func]
    fn estagios_max(&self) -> PackedInt32Array {
        let v: Vec<i32> = TRACOS.iter().map(|t| t.estagios.len() as i32).collect();
        PackedInt32Array::from(v.as_slice())
    }

    #[func]
    fn nome_estagio(&self, t: i32, e: i32) -> GString {
        if t < 0 || t as usize >= NTR || e < 0 {
            return GString::new();
        }
        match TRACOS[t as usize].estagios.get(e as usize) {
            Some(s) => GString::from(*s),
            None => GString::new(),
        }
    }

    /// [ncel, meio, planta, geração, vida, energia, máscara de organelas, promovida]; vazio se não existe
    #[func]
    fn cel_dados(&self, id: i64) -> PackedFloat32Array {
        PackedFloat32Array::from(self.m.dados_celula(id as u32).as_slice())
    }

    #[func]
    fn progresso(&self, id: i64) -> PackedInt32Array {
        PackedInt32Array::from(self.m.progresso_celula(id as u32).as_slice())
    }

    /// 0 pode evoluir, 1 outro meio, 2 só animal, 3 precisa de cloroplasto, -1 não existe
    #[func]
    fn traco_status(&self, id: i64, t: i32) -> i32 {
        if t < 0 {
            return -1;
        }
        self.m.status_traco_celula(id as u32, t as usize)
    }

    /// 1 ganhou, 0 perdeu, -1 não pode
    #[func]
    fn alternar_org(&mut self, id: i64, o: i32) -> i32 {
        if o < 0 {
            return -1;
        }
        self.m.alternar_org(id as u32, o as usize)
    }

    /// novo passo do traço, ou -1 se não pode
    #[func]
    fn mudar_traco(&mut self, id: i64, t: i32, delta: i32) -> i32 {
        if t < 0 {
            return -1;
        }
        self.m.mudar_traco(id as u32, t as usize, delta)
    }

    #[func]
    fn mudar_colonia(&mut self, id: i64, delta: i32) -> i32 {
        self.m.mudar_colonia(id as u32, delta)
    }

    #[func]
    fn resumo(&self) -> GString {
        GString::from(self.m.resumo().as_str())
    }

    #[func]
    fn exportar(&self) -> PackedFloat32Array {
        PackedFloat32Array::from(self.m.exportar().as_slice())
    }

    #[func]
    fn importar(&mut self, seed: i64, dados: PackedFloat32Array) -> bool {
        let mut w = MicroMundo::novo(seed as u64);
        if w.importar(dados.as_slice()) {
            self.m = w;
            true
        } else {
            false
        }
    }
}
