extends Node3D
# Mundo microscópico 2D. A simulação (moléculas, células, mutação, IA) roda na DLL simulador_micro (MicroSim);
# o catálogo de possibilidades vem da DLL simulador_genesis (Genesis); o planeta, da simulador_core.
# Aqui só entra o desenho (MultiMesh 2D com buffers prontos) e o controle.
# Entra pelo botão "Microscópio" (ou zoom máximo sobre a água); sai pelo botão ou afastando o zoom.

const CAM_MIN := 0.35
const CAM_MAX := 6.0
const SAVE_M := "user://micro.dat"
const NOMES_TIPO := ["Aleatória", "Rosa", "Amarela", "Azul", "Branca", "Verde"]
# capacidade fixa dos MultiMesh (nunca realoca: menos risco de crash em driver fraco)
const CAP_MOL := 4096
const CAP_CEL := 512
const CAP_INT := 8192

var pai = null
var ativo := false
var sm: Object
var gen: Object
var camada: CanvasLayer
var fundo: ColorRect
var mundo: Node2D
var anel: Node2D
var mm_mol: MultiMesh
var mm_cel: MultiMesh
var mm_int: MultiMesh
var botao: Button
var op_tipo: OptionButton
var info_lbl: Label
var mdir := Vector3(0, 1, 0)
var mt1 := Vector3(1, 0, 0)
var mt2 := Vector3(0, 0, 1)
var cx := 1200.0
var cy := 750.0
var esc := 2.0
var alt_salva := 20.0
var arrasto := 0.0
var seed_m := -1
var sel := -1
var t_ui := 0.0
var t_amb := 0.0
var t_save := 0.0
var tam := Vector2(2400, 1500)

func _ruido(freq: float) -> NoiseTexture2D:
	var n := FastNoiseLite.new()
	n.noise_type = FastNoiseLite.TYPE_SIMPLEX_SMOOTH
	n.frequency = freq
	var t := NoiseTexture2D.new()
	t.width = 256
	t.height = 256
	t.seamless = true
	t.noise = n
	return t

func _ready() -> void:
	pai = get_parent()
	process_priority = 100
	sm = MicroSim.new()
	gen = Genesis.new()
	tam = sm.tamanho()
	sm.iniciar(1)
	camada = CanvasLayer.new()
	camada.layer = 0
	camada.visible = false
	add_child(camada)
	fundo = ColorRect.new()
	fundo.mouse_filter = Control.MOUSE_FILTER_IGNORE
	camada.add_child(fundo)
	fundo.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var mat := ShaderMaterial.new()
	mat.shader = load("res://micro.gdshader") as Shader
	mat.set_shader_parameter("ondas", _ruido(0.03))
	mat.set_shader_parameter("fino", _ruido(0.08))
	fundo.material = mat
	mundo = Node2D.new()
	camada.add_child(mundo)
	mm_mol = criar_mm("res://micro_mol.gdshader", false, CAP_MOL)
	mm_cel = criar_mm("res://micro_cel.gdshader", true, CAP_CEL)
	mm_int = criar_mm("res://micro_int.gdshader", false, CAP_INT)
	anel = Node2D.new()
	anel.visible = false
	mundo.add_child(anel)
	anel.draw.connect(_desenhar_anel)
	if "--smoke" in OS.get_cmdline_user_args():
		if testar():
			print("MICRO SIM OK")
		else:
			print("SCRIPT ERROR: MICRO SIM FALHOU")
		print("MICRO OK")

func criar_mm(shader_path: String, custom: bool, cap: int) -> MultiMesh:
	var q := QuadMesh.new()
	q.size = Vector2(1, 1)
	var mm := MultiMesh.new()
	mm.transform_format = MultiMesh.TRANSFORM_2D
	mm.use_colors = true
	mm.use_custom_data = custom
	mm.mesh = q
	mm.instance_count = cap
	mm.visible_instance_count = 0
	var no := MultiMeshInstance2D.new()
	no.multimesh = mm
	var m := ShaderMaterial.new()
	m.shader = load(shader_path) as Shader
	no.material = m
	mundo.add_child(no)
	return mm

func _desenhar_anel() -> void:
	anel.draw_arc(Vector2.ZERO, 1.0, 0.0, TAU, 48, Color(1, 1, 1, 0.9), 2.5 / maxf(anel.scale.x * esc, 0.01))

func testar() -> bool:
	var t = MicroSim.new()
	t.iniciar(42)
	t.set_meio(0)
	for i in 8:
		t.criar_celula(500.0 + i * 120.0, 600.0)
	for i in 300:
		t.avancar(0.5)
	var a: PackedFloat32Array = t.render_mol(0, 0, 2400, 1500)
	var b: PackedFloat32Array = t.render_cel(0, 0, 2400, 1500)
	var c: PackedFloat32Array = t.render_int(0, 0, 2400, 1500)
	var d: PackedFloat32Array = t.exportar()
	var pr: PackedInt32Array = t.tomar_promocoes()
	var u = MicroSim.new()
	var salvo: bool = u.importar(42, d)
	var g = Genesis.new()
	var cat_ok: bool = int(g.total()) >= 400
	print("micro: ", t.resumo(), " buffers ", a.size(), "/", b.size(), "/", c.size(), " promocoes ", pr.size())
	print(g.resumo())
	return a.size() % 12 == 0 and b.size() % 16 == 0 and c.size() % 12 == 0 and salvo and cat_ok

func criar_botao() -> void:
	botao = Button.new()
	botao.text = "Microscópio"
	botao.focus_mode = Control.FOCUS_NONE
	botao.custom_minimum_size = Vector2(150, 40)
	botao.pressed.connect(alternar)
	pai.hud.add_child(botao)
	botao.position = Vector2(12, 112)
	op_tipo = OptionButton.new()
	op_tipo.focus_mode = Control.FOCUS_NONE
	for n in NOMES_TIPO:
		op_tipo.add_item("Molécula: " + n)
	op_tipo.custom_minimum_size = Vector2(150, 36)
	op_tipo.visible = false
	pai.hud.add_child(op_tipo)
	op_tipo.position = Vector2(12, 156)
	info_lbl = Label.new()
	info_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	info_lbl.custom_minimum_size = Vector2(380, 0)
	info_lbl.add_theme_font_size_override("font_size", 12)
	info_lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
	info_lbl.visible = false
	pai.hud.add_child(info_lbl)
	info_lbl.position = Vector2(12, 200)

func alternar() -> void:
	if ativo:
		sair()
	else:
		entrar()

func entrar() -> void:
	if not pai.ativo or ativo:
		return
	var d: Vector3 = pai.dir_cam()
	var nivel := (float(pai.sim.nivel_mar_raio()) - 100.0) / 5.0
	if float(pai.sim.altura_em(d)) >= nivel:
		pai.aviso = "Chegue sobre o líquido para ver o mundo microscópico"
		return
	mdir = d
	var up := Vector3(0, 1, 0) if absf(d.y) < 0.95 else Vector3(1, 0, 0)
	mt1 = up.cross(d).normalized()
	mt2 = d.cross(mt1)
	if seed_m != int(pai.seed_atual):
		seed_m = int(pai.seed_atual)
		sm.iniciar(seed_m)
	cx = tam.x * 0.5
	cy = tam.y * 0.5
	esc = 2.0
	sel = -1
	carregar()
	pai.alt = alt_salva
	ativo = true
	camada.visible = true
	# esconde o planeta 3D (não desliga o render 3D: mais estável em driver fraco)
	pai.visible = false
	pai.set_process(false)
	botao.text = "Voltar ao planeta"
	op_tipo.visible = true
	info_lbl.visible = true
	pai.aviso = "Ferramenta Molécula/Célula: clique para criar. Olhar: clique numa célula para ver os genes"

func sair(planeta: bool = true) -> void:
	if not ativo:
		return
	guardar()
	ativo = false
	camada.visible = false
	anel.visible = false
	pai.visible = true
	pai.set_process(true)
	if planeta:
		var dr := (mdir * 100.0 + mt1 * ((cx - tam.x * 0.5) * 0.01) + mt2 * ((cy - tam.y * 0.5) * 0.01)).normalized()
		pai.pitch = asin(clampf(dr.y, -1.0, 1.0))
		pai.yaw = atan2(dr.x, dr.z)
		pai.alt = 2.5
	if botao != null:
		botao.text = "Microscópio"
	op_tipo.visible = false
	info_lbl.visible = false

func guardar() -> void:
	if seed_m < 0:
		return
	var f := FileAccess.open(SAVE_M, FileAccess.WRITE)
	if f:
		f.store_var([seed_m, sm.exportar()])

func carregar() -> void:
	var f := FileAccess.open(SAVE_M, FileAccess.READ)
	if not f:
		return
	var a = f.get_var()
	if a is Array and a.size() == 2 and int(a[0]) == seed_m:
		sm.importar(seed_m, a[1])

func _notification(o: int) -> void:
	if o == NOTIFICATION_WM_CLOSE_REQUEST and ativo:
		guardar()

func zoom(f: float) -> void:
	if f > 1.0 and esc <= CAM_MIN + 0.01:
		sair()
		return
	esc = clampf(esc / f, CAM_MIN, CAM_MAX)

func mundo_em(tela: Vector2) -> Vector2:
	var t := get_viewport().get_visible_rect().size
	return Vector2(cx, cy) + (tela - t * 0.5) / esc

func usar(tela: Vector2) -> void:
	var w := mundo_em(tela)
	var f: int = pai.ferramenta
	if f == 0:
		sel = int(sm.escolher(w.x, w.y))
		pai.aviso = "Célula selecionada" if sel >= 0 else "Nenhuma célula aí"
	elif f == 1:
		sm.criar_molecula(w.x, w.y, op_tipo.selected - 1)
		pai.aviso = "Moléculas criadas"
	elif f == 2:
		if sm.criar_celula(w.x, w.y):
			pai.aviso = "Célula criada (o interior vem da água em volta)"
		else:
			pai.aviso = "Limite de células"
	else:
		pai.aviso = "Esse tipo de vida só existe no mundo visível"

func remover(tela: Vector2) -> void:
	var w := mundo_em(tela)
	var n: int = sm.remover(w.x, w.y, clampf(30.0 / esc, 10.0, 60.0))
	pai.aviso = "%d removidos" % n

func _unhandled_input(e: InputEvent) -> void:
	if pai == null or not pai.ativo or pai.mapa.visible:
		return
	if not ativo:
		if e.is_action_pressed("zoom_in") and pai.alt <= 1.65:
			entrar()
			if ativo:
				get_viewport().set_input_as_handled()
		return
	if e.is_action_pressed("menu"):
		return
	if e is InputEventMouseButton:
		get_viewport().set_input_as_handled()
		if e.pressed:
			get_viewport().gui_release_focus()
			arrasto = 0.0
		if e.is_action_pressed("zoom_in", true):
			zoom(0.85)
		elif e.is_action_pressed("zoom_out", true):
			zoom(1.18)
		elif not e.pressed and arrasto < 10.0:
			if e.is_action_released("usar"):
				usar(e.position)
			elif e.is_action_released("remover"):
				remover(e.position)
	elif e is InputEventMouseMotion:
		get_viewport().set_input_as_handled()
		arrasto += e.relative.length()
		if Input.is_action_pressed("girar") or (pai.girar_esq and Input.is_action_pressed("usar")):
			cx = clampf(cx - e.relative.x / esc, 0.0, tam.x)
			cy = clampf(cy - e.relative.y / esc, 0.0, tam.y)
	elif e is InputEventKey and e.pressed:
		if e.is_action_pressed("zoom_in", true):
			get_viewport().set_input_as_handled()
			zoom(0.85)
		elif e.is_action_pressed("zoom_out", true):
			get_viewport().set_input_as_handled()
			zoom(1.18)

func _process(delta: float) -> void:
	if pai == null:
		return
	if botao == null and pai.hud != null:
		criar_botao()
	if not ativo:
		return
	if not pai.ativo:
		sair(false)
		return
	# botões + e - da barra mexem em pai.alt: converte para o zoom daqui
	if pai.alt != alt_salva:
		var f: float = pai.alt / alt_salva
		pai.alt = alt_salva
		zoom(f)
		if not ativo:
			return
	var tela := get_viewport().get_visible_rect().size
	var v := 520.0 / esc * delta
	var foco: bool = get_viewport().gui_get_focus_owner() != null
	if pai.setas["cima"] or (not foco and Input.is_action_pressed("cima")):
		cy -= v
	if pai.setas["baixo"] or (not foco and Input.is_action_pressed("baixo")):
		cy += v
	if pai.setas["esquerda"] or (not foco and Input.is_action_pressed("esquerda")):
		cx -= v
	if pai.setas["direita"] or (not foco and Input.is_action_pressed("direita")):
		cx += v
	cx = clampf(cx, 0.0, tam.x)
	cy = clampf(cy, 0.0, tam.y)
	mundo.position = tela * 0.5 - Vector2(cx, cy) * esc
	mundo.scale = Vector2(esc, esc)
	var mat := fundo.material as ShaderMaterial
	mat.set_shader_parameter("cam", Vector2(cx, cy))
	mat.set_shader_parameter("tela", tela)
	mat.set_shader_parameter("esc", esc)
	t_amb += delta
	if t_amb >= 0.5:
		t_amb = 0.0
		sm.set_amb(float(pai.sim.get_estado(1)), float(pai.sim.get_param(5)))
	var vel: float = pai.vel
	if vel > 0.0:
		sm.avancar(minf(delta, 0.1) * vel)
		for tp in sm.tomar_promocoes():
			var r: int = int(pai.sim.semear(mdir, tp))
			var nome := "ANIMAL" if tp == 2 else "PLANTA"
			if r == 0:
				pai.aviso = "Uma colônia virou %s e foi para o planeta!" % nome
			else:
				pai.aviso = "Uma colônia virou %s, mas não coube aqui no planeta." % nome
	desenhar(tela)
	t_save += delta
	if t_save > 60.0:
		t_save = 0.0
		guardar()
	t_ui += delta
	if t_ui >= 0.25:
		t_ui = 0.0
		pai.status.text = "Mundo microscópico 2D | Tempo %dx | FPS %d | Zoom %.1fx\n%s\n%s" % [int(vel), Engine.get_frames_per_second(), esc, sm.resumo(), pai.aviso]
		if sel >= 0:
			info_lbl.text = str(sm.info(sel))
		else:
			info_lbl.text = "Ferramenta Olhar: clique numa célula para ver genes, organelas, adaptações e o último erro de cópia.\n\n" + str(pai.sim.sabor_texto()) + "\nÚltimo evento: " + str(pai.sim.ultimo_evento()) + "\n\n" + str(gen.resumo())

func aplicar(mm: MultiMesh, buf: PackedFloat32Array, passo: int, cap: int) -> void:
	var n := mini(buf.size() / passo, cap)
	buf.resize(cap * passo)
	mm.buffer = buf
	mm.visible_instance_count = n

func desenhar(tela: Vector2) -> void:
	var m := 100.0 / esc
	var a := Vector2(cx, cy) - tela * 0.5 / esc - Vector2(m, m)
	var b := Vector2(cx, cy) + tela * 0.5 / esc + Vector2(m, m)
	aplicar(mm_mol, sm.render_mol(a.x, a.y, b.x, b.y), 12, CAP_MOL)
	aplicar(mm_cel, sm.render_cel(a.x, a.y, b.x, b.y), 16, CAP_CEL)
	aplicar(mm_int, sm.render_int(a.x, a.y, b.x, b.y), 12, CAP_INT)
	if sel >= 0:
		var p: Vector3 = sm.pos_celula(sel)
		if p.z > 0.0:
			anel.position = Vector2(p.x, p.y)
			var r: float = p.z * 1.15
			anel.scale = Vector2(r, r)
			anel.visible = true
			anel.queue_redraw()
		else:
			sel = -1
			anel.visible = false
	else:
		anel.visible = false
