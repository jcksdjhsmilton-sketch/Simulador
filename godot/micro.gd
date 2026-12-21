extends Node3D
# Mundo microscópico 2D. A simulação (moléculas, células, mutação, IA) roda na DLL simulador_micro (MicroSim);
# o catálogo de possibilidades vem da DLL simulador_genesis (Genesis); o planeta, da simulador_core.
# Aqui só entra o desenho (MultiMesh 2D com buffers prontos), o menu da célula e o controle.
# Entra pelo botão "Microscópio" (ou zoom máximo sobre a água); sai pelo botão ou afastando o zoom.

const CAM_MAX := 7.0
const CAM_INI := 3.0
const SAVE_M := "user://micro.dat"
const NOMES_TIPO := ["Aleatória", "Rosa", "Amarela", "Azul", "Branca", "Verde"]
const NOMES_MEIO := ["Água", "Ácido sulfúrico", "Amônia", "Metano", "Salmoura"]
# capacidade fixa dos MultiMesh (nunca realoca: menos risco de crash em driver fraco)
const CAP_MOL := 4096
const CAP_CEL := 512
const CAP_ORG := 8192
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
var mm_org: MultiMesh
var mm_int: MultiMesh
var botao: Button
var bt_cel: Button
var bt_mundo: Button
var op_tipo: OptionButton
var pn_mundo: PanelContainer
var info_lbl: Label
# menu da célula
var painel_cel: PanelContainer
var pc_titulo: Label
var pc_col: Label
var pc_info: Label
var pc_org: Array = []
var pc_tr_lbl: Array = []
var pc_tr_mais: Array = []
var pc_tr_menos: Array = []
var nomes_org: PackedStringArray
var nomes_tr: PackedStringArray
var max_est: PackedInt32Array

var mdir := Vector3(0, 1, 0)
var mt1 := Vector3(1, 0, 0)
var mt2 := Vector3(0, 0, 1)
var cx := 1200.0
var cy := 750.0
var esc := 3.0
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
	# a ordem aqui é a ordem do desenho
	mm_mol = criar_mm("res://micro_mol.gdshader", false, CAP_MOL)
	mm_cel = criar_mm("res://micro_cel.gdshader", true, CAP_CEL)
	mm_org = criar_mm("res://micro_org.gdshader", true, CAP_ORG)
	mm_int = criar_mm("res://micro_int.gdshader", false, CAP_INT)
	anel = Node2D.new()
	anel.visible = false
	mundo.add_child(anel)
	anel.draw.connect(_desenhar_anel)
	if "--smoke" in OS.get_cmdline_user_args():
		if testar() and testar_menu():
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
	# sem isto o Godot guarda a área de desenho antiga (no canto do mapa) e some com
	# as células quando a câmera aproxima de outro lugar
	RenderingServer.canvas_item_set_custom_rect(no.get_canvas_item(), true, Rect2(Vector2(-600, -600), tam + Vector2(1200, 1200)))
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

# abre o menu numa célula de teste e aperta os botões (pega erro de script no CI)
func testar_menu() -> bool:
	var raiz := Control.new()
	add_child(raiz)
	criar_painel(raiz)
	sm.criar_celula(1200.0, 750.0)
	sel = int(sm.escolher(1200.0, 750.0))
	if sel < 0:
		return false
	atualizar_painel()
	for i in nomes_org.size():
		_org_clique(i)
	_tr_clique(0, 1)
	_col_clique(5)
	_tog_info()
	atualizar_painel()
	var o: PackedFloat32Array = sm.render_org(0, 0, 2400, 1500)
	aplicar(mm_org, o, 16, CAP_ORG)
	var ok := painel_cel.visible and o.size() > 0 and mm_org.visible_instance_count > 0 and zmin() < CAM_INI
	print("menu da celula: ", ok, " pecas ", mm_org.visible_instance_count)
	raiz.queue_free()
	sel = -1
	sm.iniciar(1)
	return ok

func _botao(texto: String, acao: Callable, largura: float = 40.0) -> Button:
	var b := Button.new()
	b.text = texto
	b.focus_mode = Control.FOCUS_NONE
	b.custom_minimum_size = Vector2(largura, 34)
	b.pressed.connect(acao)
	return b

func criar_botao() -> void:
	botao = _botao("Microscópio", alternar, 150.0)
	pai.hud.add_child(botao)
	botao.position = Vector2(12, 128)
	op_tipo = OptionButton.new()
	op_tipo.focus_mode = Control.FOCUS_NONE
	for n in NOMES_TIPO:
		op_tipo.add_item("Molécula: " + n)
	op_tipo.custom_minimum_size = Vector2(150, 36)
	op_tipo.visible = false
	pai.hud.add_child(op_tipo)
	op_tipo.position = Vector2(12, 172)
	bt_cel = _botao("Criar célula e editar", _criar_e_editar, 150.0)
	bt_cel.visible = false
	pai.hud.add_child(bt_cel)
	bt_cel.position = Vector2(12, 214)
	bt_mundo = _botao("Sobre este mundo", _tog_mundo, 150.0)
	bt_mundo.visible = false
	pai.hud.add_child(bt_mundo)
	bt_mundo.position = Vector2(12, 254)
	pn_mundo = PanelContainer.new()
	pn_mundo.visible = false
	info_lbl = Label.new()
	info_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	info_lbl.custom_minimum_size = Vector2(380, 0)
	info_lbl.add_theme_font_size_override("font_size", 13)
	pn_mundo.add_child(info_lbl)
	pai.hud.add_child(pn_mundo)
	pn_mundo.position = Vector2(12, 294)
	pai.status.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.85))
	pai.status.add_theme_constant_override("outline_size", 5)
	criar_painel(pai.hud)

# ---------- menu da célula ----------
func _rotulo(texto: String, tamanho: int = 14) -> Label:
	var l := Label.new()
	l.text = texto
	l.add_theme_font_size_override("font_size", tamanho)
	return l

func criar_painel(dono: Control) -> void:
	nomes_org = sm.nomes_org()
	nomes_tr = sm.nomes_tracos()
	max_est = sm.estagios_max()
	pc_org.clear()
	pc_tr_lbl.clear()
	pc_tr_mais.clear()
	pc_tr_menos.clear()
	painel_cel = PanelContainer.new()
	painel_cel.visible = false
	painel_cel.anchor_left = 1.0
	painel_cel.anchor_right = 1.0
	painel_cel.anchor_top = 0.0
	painel_cel.anchor_bottom = 1.0
	painel_cel.offset_left = -340.0
	painel_cel.offset_right = -8.0
	painel_cel.offset_top = 130.0
	painel_cel.offset_bottom = -120.0
	var fundo_menu := StyleBoxFlat.new()
	fundo_menu.bg_color = Color(0.05, 0.09, 0.12, 0.94)
	fundo_menu.set_corner_radius_all(8)
	fundo_menu.set_content_margin_all(8.0)
	painel_cel.add_theme_stylebox_override("panel", fundo_menu)
	dono.add_child(painel_cel)
	var vb := VBoxContainer.new()
	painel_cel.add_child(vb)
	var topo := HBoxContainer.new()
	vb.add_child(topo)
	pc_titulo = _rotulo("Célula", 14)
	pc_titulo.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	pc_titulo.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	topo.add_child(pc_titulo)
	topo.add_child(_botao("X", _fechar_painel))
	var sc := ScrollContainer.new()
	sc.size_flags_vertical = Control.SIZE_EXPAND_FILL
	sc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	sc.get_v_scroll_bar().custom_minimum_size = Vector2(22, 0)
	vb.add_child(sc)
	var lista := VBoxContainer.new()
	lista.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	sc.add_child(lista)

	lista.add_child(_rotulo("ORGANELAS (toque para pôr ou tirar)"))
	for i in nomes_org.size():
		var b := _botao(nomes_org[i], _org_clique.bind(i))
		b.alignment = HORIZONTAL_ALIGNMENT_LEFT
		lista.add_child(b)
		pc_org.append(b)

	lista.add_child(HSeparator.new())
	pc_col = _rotulo("Colônia")
	lista.add_child(pc_col)
	var hc := HBoxContainer.new()
	lista.add_child(hc)
	hc.add_child(_botao("-1", _col_clique.bind(-1), 70.0))
	hc.add_child(_botao("+1", _col_clique.bind(1), 70.0))
	hc.add_child(_botao("+5", _col_clique.bind(5), 70.0))
	var regra := _rotulo("20 células viram animal; vegetal com 15 vira planta", 12)
	regra.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	lista.add_child(regra)

	lista.add_child(HSeparator.new())
	lista.add_child(_rotulo("ADAPTAÇÕES (listas grandes)"))
	for t in nomes_tr.size():
		var h := HBoxContainer.new()
		lista.add_child(h)
		var l := _rotulo(nomes_tr[t], 12)
		l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		h.add_child(l)
		var menos := _botao("-", _tr_clique.bind(t, -1))
		h.add_child(menos)
		var mais := _botao("+", _tr_clique.bind(t, 1))
		h.add_child(mais)
		pc_tr_lbl.append(l)
		pc_tr_menos.append(menos)
		pc_tr_mais.append(mais)

	lista.add_child(HSeparator.new())
	lista.add_child(_botao("Ver genes e erro de cópia", _tog_info))
	pc_info = _rotulo("", 12)
	pc_info.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	pc_info.visible = false
	lista.add_child(pc_info)

func atualizar_painel() -> void:
	if painel_cel == null:
		return
	if sel < 0:
		painel_cel.visible = false
		return
	var d: PackedFloat32Array = sm.cel_dados(sel)
	if d.size() < 8:
		sel = -1
		painel_cel.visible = false
		return
	painel_cel.visible = true
	var meio: String = NOMES_MEIO[clampi(int(d[1]), 0, 4)]
	var linhagem := "vegetal" if d[2] > 0.5 else "célula"
	pc_titulo.text = "#%d  %s | %s | geração %d" % [sel, linhagem, meio, int(d[3])]
	var mascara := int(d[6])
	for i in pc_org.size():
		var b: Button = pc_org[i]
		var tem := (mascara & (1 << i)) != 0
		b.text = ("[X]  " if tem else "[  ]  ") + nomes_org[i]
		b.modulate = Color(0.65, 1.0, 0.65) if tem else Color(1, 1, 1)
	pc_col.text = "COLÔNIA: %d célula(s)" % int(d[0])
	var prog: PackedInt32Array = sm.progresso(sel)
	for t in pc_tr_lbl.size():
		var st: int = int(sm.traco_status(sel, t))
		var l: Label = pc_tr_lbl[t]
		var txt: String = "%s  %d/%d" % [nomes_tr[t], prog[t], max_est[t]]
		if st == 1:
			txt += "  (outro meio)"
		elif st == 2:
			txt += "  (só animal)"
		elif st == 3:
			txt += "  (precisa cloroplasto)"
		if prog[t] > 0:
			txt += "\n" + str(sm.nome_estagio(t, prog[t] - 1))
		l.text = txt
		l.modulate = Color(1, 1, 1, 1.0 if st == 0 else 0.45)
		var mais: Button = pc_tr_mais[t]
		var menos: Button = pc_tr_menos[t]
		mais.disabled = st != 0 or prog[t] >= max_est[t]
		menos.disabled = prog[t] <= 0
	if pc_info.visible:
		pc_info.text = str(sm.info(sel))

func _org_clique(i: int) -> void:
	if sel < 0:
		return
	var r: int = int(sm.alternar_org(sel, i))
	if r == 1:
		pai.aviso = "%s: adicionado" % nomes_org[i]
	elif r == 0:
		pai.aviso = "%s: removido" % nomes_org[i]
	else:
		pai.aviso = "Linhagem vegetal não ganha flagelo nem cílios"
	atualizar_painel()

func _tr_clique(t: int, delta: int) -> void:
	if sel < 0:
		return
	sm.mudar_traco(sel, t, delta)
	atualizar_painel()

func _col_clique(delta: int) -> void:
	if sel < 0:
		return
	var n: int = int(sm.mudar_colonia(sel, delta))
	pai.aviso = "Colônia com %d célula(s)" % n
	atualizar_painel()

func _tog_info() -> void:
	pc_info.visible = not pc_info.visible
	atualizar_painel()

func _tog_mundo() -> void:
	pn_mundo.visible = not pn_mundo.visible
	t_ui = 1.0

func _fechar_painel() -> void:
	sel = -1
	painel_cel.visible = false
	anel.visible = false

func _criar_e_editar() -> void:
	if not sm.criar_celula(cx, cy):
		pai.aviso = "Limite de células"
		return
	sel = int(sm.escolher(cx, cy))
	esc = maxf(esc, CAM_INI)
	pai.aviso = "Célula criada no centro da tela"
	atualizar_painel()

# ---------- entrar e sair ----------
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
	esc = CAM_INI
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
	bt_cel.visible = true
	bt_mundo.visible = true
	pai.aviso = "Toque numa célula para abrir o menu dela"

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
	bt_cel.visible = false
	bt_mundo.visible = false
	pn_mundo.visible = false
	sel = -1
	painel_cel.visible = false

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

# menor zoom: o mapa inteiro preenche a tela (mais que isso só vira pontinho)
func zmin() -> float:
	var t := get_viewport().get_visible_rect().size
	return minf(maxf(t.x / tam.x, t.y / tam.y), 1.2)

func zoom(f: float) -> void:
	var menor := zmin()
	if f > 1.0 and esc <= menor + 0.01:
		sair()
		return
	esc = clampf(esc / f, menor, CAM_MAX)

func mundo_em(tela: Vector2) -> Vector2:
	var t := get_viewport().get_visible_rect().size
	return Vector2(cx, cy) + (tela - t * 0.5) / esc

func usar(tela: Vector2) -> void:
	var w := mundo_em(tela)
	var f: int = pai.ferramenta
	if f == 0 or f == 2:
		# tocar numa célula abre o menu (ferramenta Olhar ou Célula)
		sel = int(sm.escolher(w.x, w.y))
		if sel < 0 and f == 2:
			if sm.criar_celula(w.x, w.y):
				sel = int(sm.escolher(w.x, w.y))
			else:
				pai.aviso = "Limite de células"
		if sel >= 0:
			pai.aviso = "Edite a célula no menu à direita"
		elif f == 0:
			pai.aviso = "Nenhuma célula aí"
		atualizar_painel()
	elif f == 1:
		sm.criar_molecula(w.x, w.y, op_tipo.selected - 1)
		pai.aviso = "Moléculas criadas"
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
	if t_ui >= 0.3:
		t_ui = 0.0
		pai.status.text = "Mundo microscópico 2D | Tempo %dx | FPS %d | Zoom %.1fx\n%s\n%s" % [int(vel), Engine.get_frames_per_second(), esc, sm.resumo(), pai.aviso]
		if sel >= 0:
			atualizar_painel()
		if pn_mundo.visible:
			info_lbl.text = str(pai.sim.sabor_texto()) + "\nÚltimo evento: " + str(pai.sim.ultimo_evento()) + "\n\n" + str(gen.resumo())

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
	aplicar(mm_org, sm.render_org(a.x, a.y, b.x, b.y), 16, CAP_ORG)
	aplicar(mm_int, sm.render_int(a.x, a.y, b.x, b.y), 12, CAP_INT)
	if sel >= 0:
		var p: Vector3 = sm.pos_celula(sel)
		if p.z > 0.0:
			anel.position = Vector2(p.x, p.y)
			var r: float = p.z * 1.3
			anel.scale = Vector2(r, r)
			anel.visible = true
			anel.queue_redraw()
		else:
			sel = -1
			anel.visible = false
			painel_cel.visible = false
	else:
		anel.visible = false
