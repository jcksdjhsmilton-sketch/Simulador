extends Node3D

const R := 100.0
const POR := 25
const SAVE := "user://save.dat"
const TECLAS := "user://teclas.cfg"
const NOMES := ["Olhar", "Molécula", "Célula", "Animal", "Planta", "Árvore", "Fungo", "Alien"]
const VELS := [1, 2, 5, 10, 25, 50, 100, 250, 500]
# escala de tempo: [nome, anos reais que passam por segundo em 1x]
const UNIDS := [["dia/s", 0.00273785], ["ano/s", 1.0], ["mil anos/s", 1000.0], ["mi anos/s", 1000000.0]]
const RES_BASE := 17
const RES_FINA := 33
# ação, nome, eventos padrão [tipo, código]  (m = mouse, k = tecla)
const ACOES := [
	["usar", "Usar ferramenta (clique)", [["m", 1]]],
	["remover", "Remover vida (clique)", [["m", 2]]],
	["girar", "Mover pelo planeta (arrastar)", [["m", 2]]],
	["inclinar", "Inclinar a câmera (arrastar)", [["m", 3]]],
	["zoom_in", "Aproximar", [["m", 4], ["k", KEY_E]]],
	["zoom_out", "Afastar", [["m", 5], ["k", KEY_Q]]],
	["cima", "Mover para cima", [["k", KEY_W], ["k", KEY_UP]]],
	["baixo", "Mover para baixo", [["k", KEY_S], ["k", KEY_DOWN]]],
	["esquerda", "Mover para a esquerda", [["k", KEY_A], ["k", KEY_LEFT]]],
	["direita", "Mover para a direita", [["k", KEY_D], ["k", KEY_RIGHT]]],
	["pausa", "Pausar / continuar", [["k", KEY_SPACE]]],
	["vel_mais", "Mais rápido", [["k", KEY_BRACKETRIGHT]]],
	["vel_menos", "Mais lento", [["k", KEY_BRACKETLEFT]]],
	["tempo_un", "Trocar escala de tempo", [["k", KEY_T]]],
	["ferr_ant", "Ferramenta anterior", [["k", KEY_Z]]],
	["ferr_prox", "Próxima ferramenta", [["k", KEY_X]]],
	["painel", "Painel do planeta", [["k", KEY_P]]],
	["salvar", "Salvar", [["k", KEY_F5]]],
	["menu", "Menu / voltar", [["k", KEY_ESCAPE]]],
]

var sim: Object
var cam: Camera3D
var env: Environment
var estrelas: MeshInstance3D
var mms := []
var chunks := {}
var centros := []
var terra: ShaderMaterial
var mat_agua: ShaderMaterial
var mat_nuvem: ShaderMaterial
var nuvens: MeshInstance3D
var lua: MeshInstance3D
var status: Label
var aviso := ""
var menu: Control
var hud: Control
var painel: PanelContainer
var mapa: Control
var mapa_botoes := {}
var esperando := ""
var girar_esq := true
var seed_edit: LineEdit
var op_ferr: OptionButton
var op_un: OptionButton
var sliders := []
var lua_btn: CheckButton
var setas := {"cima": false, "baixo": false, "esquerda": false, "direita": false}
var pal_mol := [Color(1.0, 0.6, 0.65), Color(0.95, 0.8, 0.3), Color(0.55, 0.65, 0.8), Color(1.0, 1.0, 1.0), Color(0.7, 0.82, 0.4)]
var ativo := false
var tinha_vida := false
var seed_atual := 0
var vel := 1.0
var vel_ant := 1.0
var unid := 3
var ferramenta := 0
var yaw := 0.0
var pitch := 0.3
var alt := 180.0
var gr := 100.0
var inc := 0.85
var micro := 0.0
var arrasto := 0.0
var t_sim := 0.0
var t_ui := 0.0
var t_save := 0.0
var t_lua := 0.0

func _ready() -> void:
	sim = SimMundo.new()
	for f in 6:
		for cy in 8:
			for cx in 8:
				centros.append(sim.chunk_centro(f, cx, cy))
	iniciar_teclas(true)
	criar_cena()
	criar_ui()
	if "--smoke" in OS.get_cmdline_user_args():
		smoke()

func smoke() -> void:
	comecar(42)
	sim.set_param(2, 4000.0)
	sim.set_param(3, 0.3)
	for i in 40:
		sim.avancar(5.0e7)
	var agua: float = sim.get_estado(2)
	for i in 200:
		sim.semear(Vector3(randf() - 0.5, randf() - 0.5, randf() - 0.5).normalized(), 1 + i % 6)
	sim.avancar(2.0)
	atualizar_chunks()
	desenhar()
	alt = 3.0
	for k in 8:
		atualizar_chunks()
	var fino := false
	var com_agua := 0
	for c in chunks.values():
		if c.r == RES_FINA:
			fino = true
		if c.w != null:
			com_agua += 1
	var rr: float = sim.raio_em(Vector3(0, 1, 0))
	var rem: int = sim.remover(Vector3(0, 1, 0), 5.0)
	print("chunks %d fino %s agua_chunks %d agua %.2f raio %.2f removidos %d" % [chunks.size(), str(fino), com_agua, agua, rr, rem])
	var ok := chunks.size() > 0 and int(sim.num_entidades()) >= 0 and fino and rr > 90.0 and agua > 0.05
	print("SMOKE OK" if ok else "SMOKE FALHOU")
	ativo = false
	get_tree().quit(0 if ok else 1)

# ---------- teclas / mapeamento ----------
func evento(tipo: String, cod: int) -> InputEvent:
	if tipo == "m":
		var m := InputEventMouseButton.new()
		m.button_index = cod as MouseButton
		return m
	var k := InputEventKey.new()
	k.physical_keycode = cod as Key
	return k

func iniciar_teclas(usar_cfg: bool) -> void:
	var cf := ConfigFile.new()
	var tem := usar_cfg and cf.load(TECLAS) == OK and int(cf.get_value("opcoes", "versao", 1)) >= 2
	for a in ACOES:
		var nome: String = a[0]
		if not InputMap.has_action(nome):
			InputMap.add_action(nome)
		InputMap.action_erase_events(nome)
		var lista: Array = a[2]
		if tem and cf.has_section_key("teclas", nome):
			lista = cf.get_value("teclas", nome)
		for ev in lista:
			InputMap.action_add_event(nome, evento(ev[0], int(ev[1])))
	girar_esq = true
	if tem:
		girar_esq = bool(cf.get_value("opcoes", "girar_esq", true))

func gravar_teclas() -> void:
	var cf := ConfigFile.new()
	for a in ACOES:
		var nome: String = a[0]
		var l := []
		for ev in InputMap.action_get_events(nome):
			if ev is InputEventMouseButton:
				l.append(["m", int(ev.button_index)])
			elif ev is InputEventKey:
				l.append(["k", int(ev.physical_keycode)])
		cf.set_value("teclas", nome, l)
	cf.set_value("opcoes", "girar_esq", girar_esq)
	cf.set_value("opcoes", "versao", 2)
	cf.save(TECLAS)

func nome_ev(ev: InputEvent) -> String:
	if ev is InputEventMouseButton:
		var n := {1: "Botão esquerdo", 2: "Botão direito", 3: "Botão do meio", 4: "Roda para cima", 5: "Roda para baixo"}
		return str(n.get(int(ev.button_index), "Botão %d" % int(ev.button_index)))
	if ev is InputEventKey:
		return OS.get_keycode_string(ev.physical_keycode)
	return "?"

func atualizar_mapa() -> void:
	for a in ACOES:
		var nome: String = a[0]
		var b: Button = mapa_botoes[nome]
		if esperando == nome:
			b.text = "Aperte uma tecla ou botão..."
			continue
		var ns := []
		for ev in InputMap.action_get_events(nome):
			ns.append(nome_ev(ev))
		b.text = " / ".join(ns) if ns.size() > 0 else "(nenhum)"

func esperar(nome: String) -> void:
	esperando = nome
	atualizar_mapa()

func abrir_mapa() -> void:
	mapa.visible = true
	atualizar_mapa()

func fechar_mapa() -> void:
	esperando = ""
	mapa.visible = false

func restaurar_teclas() -> void:
	esperando = ""
	iniciar_teclas(false)
	gravar_teclas()
	atualizar_mapa()

func tog_esq(on: bool) -> void:
	girar_esq = on
	gravar_teclas()

func _input(e: InputEvent) -> void:
	if esperando == "":
		return
	var novo: InputEvent = null
	if e is InputEventKey and e.pressed and not e.echo:
		if e.physical_keycode == KEY_ESCAPE:
			esperando = ""
			atualizar_mapa()
			get_viewport().set_input_as_handled()
			return
		var kc: int = int(e.physical_keycode)
		if kc == 0:
			kc = int(e.keycode)
		novo = evento("k", kc)
	elif e is InputEventMouseButton and e.pressed:
		novo = evento("m", int(e.button_index))
	if novo != null:
		InputMap.action_erase_events(esperando)
		InputMap.action_add_event(esperando, novo)
		esperando = ""
		gravar_teclas()
		atualizar_mapa()
		get_viewport().set_input_as_handled()

# ---------- cena ----------
func ruido(tipo: int, freq: float, ret: int = FastNoiseLite.RETURN_DISTANCE2_SUB) -> NoiseTexture2D:
	var n := FastNoiseLite.new()
	n.noise_type = tipo
	n.frequency = freq
	n.cellular_return_type = ret
	var t := NoiseTexture2D.new()
	t.width = 256
	t.height = 256
	t.seamless = true
	t.noise = n
	return t

func material(codigo: String) -> ShaderMaterial:
	var s := Shader.new()
	s.code = codigo
	var m := ShaderMaterial.new()
	m.shader = s
	return m

func material_arq(caminho: String) -> ShaderMaterial:
	var m := ShaderMaterial.new()
	m.shader = load(caminho) as Shader
	return m

func criar_cena() -> void:
	env = Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color(0.04, 0.035, 0.09)
	var we := WorldEnvironment.new()
	we.environment = env
	add_child(we)
	cam = Camera3D.new()
	cam.near = 0.5
	cam.far = 3000.0
	add_child(cam)

	terra = material_arq("res://terra.gdshader")
	terra.set_shader_parameter("manchas", ruido(FastNoiseLite.TYPE_SIMPLEX_SMOOTH, 0.02))
	terra.set_shader_parameter("rachas", ruido(FastNoiseLite.TYPE_CELLULAR, 0.04))

	mat_agua = material_arq("res://agua.gdshader")
	mat_agua.set_shader_parameter("ondas", ruido(FastNoiseLite.TYPE_SIMPLEX_SMOOTH, 0.03))
	mat_agua.set_shader_parameter("fino", ruido(FastNoiseLite.TYPE_SIMPLEX_SMOOTH, 0.08))
	mat_agua.set_shader_parameter("pontos", ruido(FastNoiseLite.TYPE_CELLULAR, 0.04, FastNoiseLite.RETURN_DISTANCE))

	mat_nuvem = material_arq("res://nuvem.gdshader")
	mat_nuvem.set_shader_parameter("ruido", ruido(FastNoiseLite.TYPE_SIMPLEX_SMOOTH, 0.025))
	var esf := SphereMesh.new()
	esf.radius = 106.5
	esf.height = 213.0
	esf.radial_segments = 64
	esf.rings = 32
	nuvens = MeshInstance3D.new()
	nuvens.mesh = esf
	nuvens.material_override = mat_nuvem
	nuvens.visible = false
	add_child(nuvens)

	var bicho := material("""shader_type spatial;
render_mode unshaded, cull_disabled;
void fragment() {
	float luz = 0.6 + 0.45 * max(dot(NORMAL, normalize(vec3(0.4, 0.6, 0.7))), 0.0);
	float rim = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 2.5);
	ALBEDO = pow(COLOR.rgb * luz + vec3(0.12) * rim, vec3(2.2));
}""")
	for forma in formas():
		var mm := MultiMesh.new()
		mm.transform_format = MultiMesh.TRANSFORM_3D
		mm.use_colors = true
		mm.mesh = malha(forma)
		var no := MultiMeshInstance3D.new()
		no.multimesh = mm
		no.material_override = bicho
		no.custom_aabb = AABB(Vector3(-130, -130, -130), Vector3(260, 260, 260))
		add_child(no)
		mms.append(mm)

	lua = MeshInstance3D.new()
	lua.mesh = malha([[Vector3.ZERO, Vector3(12, 12, 12), Color(0.7, 0.7, 0.72)]])
	lua.material_override = bicho
	add_child(lua)

	var pts := PackedVector3Array()
	for i in 700:
		pts.append(Vector3(randfn(0, 1), randfn(0, 1), randfn(0, 1)).normalized() * 1500.0)
	var a := []
	a.resize(Mesh.ARRAY_MAX)
	a[Mesh.ARRAY_VERTEX] = pts
	var am := ArrayMesh.new()
	am.add_surface_from_arrays(Mesh.PRIMITIVE_POINTS, a)
	var sm := StandardMaterial3D.new()
	sm.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	sm.use_point_size = true
	sm.point_size = 2.0
	estrelas = MeshInstance3D.new()
	estrelas.mesh = am
	estrelas.material_override = sm
	add_child(estrelas)

# cada forma: [centro, raios, cor]. Ordem: molécula, célula, animal, planta, árvore, fungo, peixe
func formas() -> Array:
	var b := Color(1, 1, 1)
	var c := Color(0.85, 0.85, 0.85)
	var olho := Color(0.08, 0.05, 0.05)
	var animal := [[Vector3(0, 0.1, 0), Vector3(0.34, 0.32, 0.34), c]]
	for i in 5:
		var d := Vector3(cos(TAU * i / 5.0), 0, sin(TAU * i / 5.0))
		animal.append([d * 0.34 + Vector3(0, -0.14, 0), Vector3(0.11, 0.18, 0.11), c])
		animal.append([d * 0.42 + Vector3(0, -0.34, 0), Vector3(0.09, 0.08, 0.09), b])
	for x in [-0.12, 0.12]:
		animal.append([Vector3(x, 0.22, 0.31), Vector3(0.045, 0.045, 0.045), olho])
	var planta := []
	for d in [Vector3(0, 0, 0), Vector3(0.25, -0.1, 0.1), Vector3(-0.22, -0.12, 0.15), Vector3(0.05, -0.15, -0.25)]:
		planta.append([d, Vector3(0.07, 0.5, 0.07), c])
	return [
		[[Vector3.ZERO, Vector3(0.22, 0.22, 0.22), b], [Vector3(0.3, 0.1, 0), Vector3(0.15, 0.15, 0.15), c], [Vector3(-0.2, 0.2, 0.2), Vector3(0.13, 0.13, 0.13), c]],
		[[Vector3.ZERO, Vector3(0.5, 0.3, 0.45), c], [Vector3(0.1, 0.24, 0), Vector3(0.16, 0.12, 0.16), Color(0.5, 0.45, 0.45)]],
		animal,
		planta,
		[[Vector3(0, -0.2, 0), Vector3(0.1, 0.35, 0.1), Color(1, 0.55, 0.6)], [Vector3(0, 0.22, 0), Vector3(0.45, 0.28, 0.45), b]],
		[[Vector3(0, -0.2, 0), Vector3(0.12, 0.3, 0.12), b], [Vector3(0, 0.14, 0), Vector3(0.42, 0.18, 0.42), c]],
		[[Vector3.ZERO, Vector3(0.24, 0.22, 0.48), c], [Vector3(0, 0, -0.55), Vector3(0.04, 0.24, 0.15), b], [Vector3(-0.12, 0.14, 0.34), Vector3(0.05, 0.05, 0.05), olho], [Vector3(0.12, 0.14, 0.34), Vector3(0.05, 0.05, 0.05), olho]],
	]

func malha(forma: Array) -> ArrayMesh:
	var v := []
	var n := []
	var c := []
	var idx := []
	for f in forma:
		var base := v.size()
		for i in 6:
			var t := PI * i / 5.0
			for j in 9:
				var u := Vector3(sin(t) * cos(TAU * j / 8.0), cos(t), sin(t) * sin(TAU * j / 8.0))
				v.append(f[0] + u * f[1])
				n.append(u)
				c.append(f[2])
		for i in 5:
			for j in 8:
				var k := base + i * 9 + j
				idx.append_array([k, k + 1, k + 9, k + 1, k + 10, k + 9])
	var a := []
	a.resize(Mesh.ARRAY_MAX)
	a[Mesh.ARRAY_VERTEX] = PackedVector3Array(v)
	a[Mesh.ARRAY_NORMAL] = PackedVector3Array(n)
	a[Mesh.ARRAY_COLOR] = PackedColorArray(c)
	a[Mesh.ARRAY_INDEX] = PackedInt32Array(idx)
	var m := ArrayMesh.new()
	m.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, a)
	return m

# ---------- interface ----------
func botao(pai: Node, texto: String, acao: Callable) -> Button:
	var b := Button.new()
	b.text = texto
	b.custom_minimum_size = Vector2(52, 40)
	b.focus_mode = Control.FOCUS_NONE
	b.pressed.connect(acao)
	pai.add_child(b)
	return b

# seta na tela: enquanto está apertada, move a câmera (serve para toque e mouse)
func seta(pai: Node, texto: String, acao: String) -> Button:
	var b := Button.new()
	b.text = texto
	b.custom_minimum_size = Vector2(56, 48)
	b.focus_mode = Control.FOCUS_NONE
	b.button_down.connect(func(): setas[acao] = true)
	b.button_up.connect(func(): setas[acao] = false)
	pai.add_child(b)
	return b

func vazio() -> Control:
	var c := Control.new()
	c.custom_minimum_size = Vector2(56, 48)
	c.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return c

func criar_ui() -> void:
	var ui := CanvasLayer.new()
	add_child(ui)

	menu = CenterContainer.new()
	ui.add_child(menu)
	menu.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var vb := VBoxContainer.new()
	vb.custom_minimum_size = Vector2(360, 0)
	menu.add_child(vb)
	var titulo := Label.new()
	titulo.text = "SIMULADOR DE VIDA"
	titulo.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	vb.add_child(titulo)
	seed_edit = LineEdit.new()
	seed_edit.placeholder_text = "Seed (vazio = aleatória)"
	vb.add_child(seed_edit)
	botao(vb, "Criar planeta", criar_pela_seed)
	botao(vb, "Continuar", carregar)
	botao(vb, "Controles", abrir_mapa)
	botao(vb, "Sair", func(): get_tree().quit())

	hud = Control.new()
	ui.add_child(hud)
	hud.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	hud.mouse_filter = Control.MOUSE_FILTER_IGNORE
	hud.visible = false
	status = Label.new()
	status.position = Vector2(12, 8)
	hud.add_child(status)

	# barras de baixo: linha 1 = tempo, linha 2 = ferramentas
	var baixo := VBoxContainer.new()
	baixo.mouse_filter = Control.MOUSE_FILTER_IGNORE
	hud.add_child(baixo)
	var barra := HBoxContainer.new()
	baixo.add_child(barra)
	var barra2 := HBoxContainer.new()
	baixo.add_child(barra2)
	botao(barra, "Pausa", func(): vel = 0.0)
	for x in [1, 2, 5]:
		botao(barra, "%dx" % x, func(): vel = float(x))
	var custom := SpinBox.new()
	custom.min_value = 1
	custom.max_value = 500
	custom.value = 50
	custom.suffix = "x"
	barra.add_child(custom)
	botao(barra, "Usar", func(): vel = custom.value)
	op_un = OptionButton.new()
	op_un.focus_mode = Control.FOCUS_NONE
	for u in UNIDS:
		op_un.add_item(u[0])
	op_un.select(unid)
	op_un.item_selected.connect(func(i): unid = i)
	barra.add_child(op_un)
	op_ferr = OptionButton.new()
	op_ferr.focus_mode = Control.FOCUS_NONE
	for nome in NOMES:
		op_ferr.add_item(nome)
	op_ferr.item_selected.connect(func(i): ferramenta = i)
	barra2.add_child(op_ferr)
	botao(barra2, "Planeta", func(): painel.visible = not painel.visible)
	botao(barra2, "+", func(): zoom(0.8))
	botao(barra2, "-", func(): zoom(1.25))
	botao(barra2, "Teclas", abrir_mapa)
	botao(barra2, "Salvar", salvar)
	botao(barra2, "Menu", voltar)
	baixo.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_WIDE, Control.PRESET_MODE_MINSIZE, 8)
	baixo.grow_vertical = Control.GROW_DIRECTION_BEGIN

	# setas na tela (canto inferior esquerdo, acima das barras)
	var dpad := GridContainer.new()
	dpad.columns = 3
	dpad.mouse_filter = Control.MOUSE_FILTER_IGNORE
	dpad.custom_minimum_size = Vector2(176, 100)
	hud.add_child(dpad)
	dpad.add_child(vazio())
	seta(dpad, "^", "cima")
	dpad.add_child(vazio())
	seta(dpad, "<", "esquerda")
	seta(dpad, "v", "baixo")
	seta(dpad, ">", "direita")
	dpad.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_LEFT, Control.PRESET_MODE_MINSIZE, 8)
	dpad.grow_vertical = Control.GROW_DIRECTION_BEGIN
	dpad.offset_top -= 100.0
	dpad.offset_bottom -= 100.0

	painel = PanelContainer.new()
	hud.add_child(painel)
	var pv := VBoxContainer.new()
	pv.custom_minimum_size = Vector2(260, 0)
	painel.add_child(pv)
	for p in [[0, "Inclinação", 0.0, 90.0], [2, "Temperatura do núcleo", 1000.0, 8000.0], [3, "Reflexão das nuvens", 0.0, 0.95], [4, "Taxa de chuva", 0.0, 1.0], [5, "Mutação celular", 0.0, 1.0]]:
		var l := Label.new()
		l.text = p[1]
		pv.add_child(l)
		var s := HSlider.new()
		s.focus_mode = Control.FOCUS_NONE
		s.min_value = p[2]
		s.max_value = p[3]
		s.step = (p[3] - p[2]) / 200.0
		s.value_changed.connect(func(v): sim.set_param(p[0], v))
		pv.add_child(s)
		sliders.append([p[0], s])
	lua_btn = CheckButton.new()
	lua_btn.text = "Lua"
	lua_btn.focus_mode = Control.FOCUS_NONE
	lua_btn.toggled.connect(func(on): sim.set_param(1, 1.0 if on else 0.0))
	pv.add_child(lua_btn)
	painel.set_anchors_and_offsets_preset(Control.PRESET_TOP_RIGHT, Control.PRESET_MODE_MINSIZE, 8)
	painel.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	painel.visible = false

	criar_mapa(ui)

func criar_mapa(ui: CanvasLayer) -> void:
	mapa = CenterContainer.new()
	ui.add_child(mapa)
	mapa.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mapa.visible = false
	var pn := PanelContainer.new()
	mapa.add_child(pn)
	var vb := VBoxContainer.new()
	pn.add_child(vb)
	var t := Label.new()
	t.text = "CONTROLES: clique no botão e aperte a nova tecla ou botão do mouse (Esc cancela)"
	vb.add_child(t)
	var sc := ScrollContainer.new()
	sc.custom_minimum_size = Vector2(620, 340)
	vb.add_child(sc)
	var grade := VBoxContainer.new()
	grade.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	sc.add_child(grade)
	for a in ACOES:
		var h := HBoxContainer.new()
		grade.add_child(h)
		var l := Label.new()
		l.text = a[1]
		l.custom_minimum_size = Vector2(300, 0)
		h.add_child(l)
		var b := Button.new()
		b.custom_minimum_size = Vector2(260, 34)
		b.focus_mode = Control.FOCUS_NONE
		var nome: String = a[0]
		b.pressed.connect(func(): esperar(nome))
		h.add_child(b)
		mapa_botoes[nome] = b
	var ce := CheckButton.new()
	ce.text = "Arrastar com o botão esquerdo também move (bom para toque)"
	ce.button_pressed = girar_esq
	ce.focus_mode = Control.FOCUS_NONE
	ce.toggled.connect(tog_esq)
	vb.add_child(ce)
	var hb := HBoxContainer.new()
	vb.add_child(hb)
	botao(hb, "Restaurar padrão", restaurar_teclas)
	botao(hb, "Fechar", fechar_mapa)

# ---------- jogo ----------
func criar_pela_seed() -> void:
	var t := seed_edit.text.strip_edges()
	if t == "":
		randomize()
		comecar(randi())
	else:
		comecar(t.to_int() if t.is_valid_int() else t.hash())

func comecar(s: int) -> void:
	seed_atual = s
	sim.iniciar(s)
	entrar()

func entrar() -> void:
	for i in chunks.keys():
		liberar(i)
	for p in sliders:
		p[1].set_value_no_signal(sim.get_param(p[0]))
	lua_btn.set_pressed_no_signal(sim.get_param(1) > 0.5)
	# planeta sem vida: começa acelerado (milhões de anos/s); com vida: 1 ano/s
	var vida := int(sim.num_entidades()) > 0
	unid = 1 if vida else 3
	vel = 1.0 if vida else 5.0
	op_un.select(unid)
	tinha_vida = vida
	micro = 0.0
	alt = 180.0
	gr = R
	ativo = true
	menu.visible = false
	hud.visible = true

func salvar() -> void:
	if not ativo:
		return
	var f := FileAccess.open(SAVE, FileAccess.WRITE)
	if f:
		f.store_var([seed_atual, sim.exportar()])
		aviso = "Salvo"

func carregar() -> void:
	var f := FileAccess.open(SAVE, FileAccess.READ)
	if not f:
		return
	var a = f.get_var()
	if a is Array and a.size() == 2 and sim.importar(a[0], a[1]):
		seed_atual = a[0]
		entrar()

func voltar() -> void:
	salvar()
	for k in setas:
		setas[k] = false
	ativo = false
	alt = 180.0
	hud.visible = false
	menu.visible = true

func _notification(o: int) -> void:
	if o == NOTIFICATION_WM_CLOSE_REQUEST:
		salvar()

func dir_cam() -> Vector3:
	return Vector3(cos(pitch) * sin(yaw), sin(pitch), cos(pitch) * cos(yaw))

func zoom(f: float) -> void:
	alt = clampf(alt * f, 1.6, 350.0)

func pausar() -> void:
	if vel > 0.0:
		vel_ant = vel
		vel = 0.0
	else:
		vel = vel_ant

func mudar_vel(s: int) -> void:
	var i := 0
	for k in VELS.size():
		if float(VELS[k]) <= maxf(vel, 1.0):
			i = k
	i = clampi(i + s, 0, VELS.size() - 1)
	vel = float(VELS[i])

func trocar_un(s: int) -> void:
	unid = posmod(unid + s, UNIDS.size())
	op_un.select(unid)

func trocar_ferr(s: int) -> void:
	ferramenta = posmod(ferramenta + s, NOMES.size())
	op_ferr.select(ferramenta)

func _unhandled_input(e: InputEvent) -> void:
	if e.is_action_pressed("menu"):
		if mapa.visible:
			fechar_mapa()
		elif ativo:
			voltar()
		return
	if not ativo or mapa.visible:
		return
	if e is InputEventMouseButton:
		if e.pressed:
			get_viewport().gui_release_focus()
			arrasto = 0.0
		if e.is_action_pressed("zoom_in", true):
			zoom(0.85)
		elif e.is_action_pressed("zoom_out", true):
			zoom(1.18)
		elif not e.pressed and arrasto < 10.0:
			if e.is_action_released("usar") and ferramenta > 0:
				semear(e.position)
			elif e.is_action_released("remover"):
				remover(e.position)
	elif e is InputEventMouseMotion:
		arrasto += e.relative.length()
		var k := 0.005 * clampf(alt / 180.0, 0.0035, 1.0)
		if Input.is_action_pressed("inclinar"):
			inc = clampf(inc + e.relative.y * 0.005, 0.0, 1.25)
		elif Input.is_action_pressed("girar") or (girar_esq and Input.is_action_pressed("usar")):
			yaw -= e.relative.x * k
			pitch = clampf(pitch + e.relative.y * k, -1.45, 1.45)
	elif e is InputEventKey and e.pressed:
		if e.is_action_pressed("zoom_in", true):
			zoom(0.85)
		elif e.is_action_pressed("zoom_out", true):
			zoom(1.18)
		elif e.is_action_pressed("pausa"):
			pausar()
		elif e.is_action_pressed("vel_mais"):
			mudar_vel(1)
		elif e.is_action_pressed("vel_menos"):
			mudar_vel(-1)
		elif e.is_action_pressed("tempo_un"):
			trocar_un(1)
		elif e.is_action_pressed("ferr_prox"):
			trocar_ferr(1)
		elif e.is_action_pressed("ferr_ant"):
			trocar_ferr(-1)
		elif e.is_action_pressed("painel"):
			painel.visible = not painel.visible
		elif e.is_action_pressed("salvar"):
			salvar()

func movimento(delta: float) -> void:
	if mapa.visible:
		return
	var foco := get_viewport().gui_get_focus_owner() != null
	var v := clampf(alt * 0.9, 2.5, 70.0) / gr * delta
	var cq := maxf(cos(pitch), 0.15)
	if setas["cima"] or (not foco and Input.is_action_pressed("cima")):
		pitch = clampf(pitch + v, -1.45, 1.45)
	if setas["baixo"] or (not foco and Input.is_action_pressed("baixo")):
		pitch = clampf(pitch - v, -1.45, 1.45)
	if setas["esquerda"] or (not foco and Input.is_action_pressed("esquerda")):
		yaw -= v / cq
	if setas["direita"] or (not foco and Input.is_action_pressed("direita")):
		yaw += v / cq

# ponto do chão sob o cursor (acompanha o relevo, não só uma esfera)
func ponto_chao(tela: Vector2) -> Vector3:
	var o := cam.project_ray_origin(tela)
	var d := cam.project_ray_normal(tela)
	var r := gr
	var p := Vector3.ZERO
	for i in 4:
		var b := o.dot(d)
		var h := b * b - o.length_squared() + r * r
		if h < 0.0:
			return p
		var t := -b - sqrt(h)
		if t <= 0.0:
			return p
		p = o + d * t
		r = float(sim.raio_em(p.normalized()))
	return p

func semear(tela: Vector2) -> void:
	var p := ponto_chao(tela)
	if p == Vector3.ZERO:
		return
	var r: int = sim.semear(p.normalized(), ferramenta - 1)
	aviso = ["Vida criada", "Limite de população", "Lugar ruim para esse tipo"][r]

func remover(tela: Vector2) -> void:
	var p := ponto_chao(tela)
	if p == Vector3.ZERO:
		return
	var n: int = sim.remover(p.normalized(), clampf(alt * 0.05, 2.5, 10.0))
	aviso = "%d removidos" % n

func liberar(i: int) -> void:
	var c: Dictionary = chunks[i]
	c.n.queue_free()
	if c.w != null:
		c.w.queue_free()
	chunks.erase(i)

func atualizar_chunks() -> void:
	var d := dir_cam()
	var lim := cos(acos(R / (R + alt)) + 0.42)
	var ver := int(sim.get_estado(5))
	var quer := []
	for i in 384:
		var k: float = centros[i].dot(d)
		if k >= lim:
			var ang := acos(clampf(k, -1.0, 1.0))
			var res := RES_BASE
			if chunks.has(i) and chunks[i].r == RES_FINA:
				if alt < 90.0 and ang < 0.7:
					res = RES_FINA
			elif alt < 60.0 and ang < 0.5:
				res = RES_FINA
			if not chunks.has(i):
				quer.append([k + 1.0, i, res])
			elif chunks[i].v != ver or chunks[i].r != res:
				quer.append([k, i, res])
		elif k < lim - 0.1 and chunks.has(i):
			liberar(i)
	quer.sort_custom(func(a, b): return a[0] > b[0])
	for j in mini(quer.size(), 6):
		criar_chunk(quer[j][1], ver, quer[j][2])

# uvs: no terreno = [altura, mancha de vegetação]; na água x = altura do leito
func malha_de(v: PackedVector3Array, n: PackedVector3Array, c: PackedColorArray, uv: PackedVector2Array, idx: PackedInt32Array) -> ArrayMesh:
	var a := []
	a.resize(Mesh.ARRAY_MAX)
	a[Mesh.ARRAY_VERTEX] = v
	a[Mesh.ARRAY_NORMAL] = n
	if c.size() > 0:
		a[Mesh.ARRAY_COLOR] = c
	a[Mesh.ARRAY_TEX_UV] = uv
	a[Mesh.ARRAY_INDEX] = idx
	var m := ArrayMesh.new()
	m.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, a)
	return m

func criar_chunk(i: int, ver: int, res: int) -> void:
	sim.gerar_chunk_n(i / 64, i % 8, (i / 8) % 8, res)
	var m := malha_de(sim.chunk_verts(), sim.chunk_normais(), sim.chunk_cores(), sim.chunk_uvs(), sim.chunk_indices())
	var wm: ArrayMesh = null
	if sim.tem_agua():
		wm = malha_de(sim.agua_verts(), sim.agua_normais(), PackedColorArray(), sim.agua_uvs(), sim.agua_indices())
	if not chunks.has(i):
		var no := MeshInstance3D.new()
		no.material_override = terra
		add_child(no)
		chunks[i] = {"n": no, "w": null, "v": ver, "r": res}
	var c: Dictionary = chunks[i]
	c.n.mesh = m
	c.v = ver
	c.r = res
	if wm != null:
		if c.w == null:
			var nw := MeshInstance3D.new()
			nw.material_override = mat_agua
			nw.extra_cull_margin = 8.0
			add_child(nw)
			c.w = nw
		c.w.mesh = wm
	elif c.w != null:
		c.w.queue_free()
		c.w = null

func desenhar() -> void:
	var buf: PackedFloat32Array = sim.render_entidades()
	var d: PackedFloat32Array = sim.exportar()
	var grupos := [[], [], [], [], [], [], []]
	for k in mini(int(d[11]), 800):
		var o := 12 + k * POR
		var t := int(d[o])
		if t == 2 and int(d[o + 1]) == 1:
			t = 6
		grupos[t].append(k)
	for t in 7:
		var b := PackedFloat32Array()
		for k in grupos[t]:
			b.append_array(buf.slice(k * 16, k * 16 + 16))
		if t == 0:
			# moléculas coloridas (estáveis por indivíduo)
			for i in grupos[0].size():
				var kk: int = grupos[0][i]
				var oo := 12 + kk * POR + 9
				var col: Color = pal_mol[int(fposmod(d[oo] * 97.0 + d[oo + 1] * 31.0, 5.0))]
				b[i * 16 + 12] = col.r
				b[i * 16 + 13] = col.g
				b[i * 16 + 14] = col.b
		if t == 2:
			for o in range(12, b.size(), 16):
				if b[o + 2] < 0.5:
					b[o] = 0.9
					b[o + 1] = 0.6
					b[o + 2] = 0.38
		var mm: MultiMesh = mms[t]
		if mm.instance_count != grupos[t].size():
			mm.instance_count = grupos[t].size()
		if grupos[t].size() > 0:
			mm.buffer = b

func _process(delta: float) -> void:
	if ativo:
		movimento(delta)
		gr = lerpf(gr, float(sim.raio_em(dir_cam())), clampf(delta * 8.0, 0.0, 1.0))
	else:
		yaw += delta * 0.05
		gr = R
	var d := dir_cam()
	var norte := Vector3(-sin(pitch) * sin(yaw), cos(pitch), -sin(pitch) * cos(yaw))
	var tilt := inc * (1.0 - smoothstep(30.0, 160.0, alt))
	cam.near = clampf(alt * 0.08, 0.05, 0.5)
	var pos := d * gr + (d * cos(tilt) - norte * sin(tilt)) * alt
	if ativo:
		var rc := float(sim.raio_em(pos.normalized())) + 0.6
		if pos.length() < rc:
			pos = pos.normalized() * rc
	cam.position = pos
	cam.look_at(d * gr, norte)

	# nível do mar e ambiente microscópico (zoom perto da água)
	var nivel := -1.0
	var alvo_micro := 0.0
	if ativo:
		nivel = (float(sim.nivel_mar_raio()) - R) / 5.0
		if float(sim.altura_em(d)) < nivel:
			alvo_micro = 1.0 - smoothstep(6.0, 24.0, alt)
	micro = lerpf(micro, alvo_micro, clampf(delta * 3.0, 0.0, 1.0))

	var haze := 1.0 - clampf((alt - 15.0) / 70.0, 0.0, 1.0)
	if not ativo:
		haze = 0.0
	env.background_color = Color(0.04, 0.035, 0.09).lerp(Color(0.5, 0.68, 0.78), haze).lerp(Color(0.3, 0.58, 0.62), micro)
	estrelas.visible = haze < 0.5
	t_lua += delta * 0.1
	lua.position = Vector3(cos(t_lua), 0.2, sin(t_lua)) * 420.0
	lua.visible = ativo and sim.get_param(1) > 0.5
	if not ativo:
		return

	var atm := clampf((alt - 40.0) / 150.0, 0.0, 1.0)
	var tp: float = sim.get_estado(1)
	var ag: float = sim.get_estado(2)
	var vg: float = sim.get_estado(4)
	for m in [terra, mat_agua]:
		m.set_shader_parameter("atm", atm)
		m.set_shader_parameter("nivel", nivel)
		m.set_shader_parameter("temp", tp)
		m.set_shader_parameter("micro", micro)
	terra.set_shader_parameter("veg", vg)
	var cob := clampf(0.25 + float(sim.get_param(4)) * 0.5, 0.0, 0.9) * clampf(ag * 5.0, 0.0, 1.0) * (1.0 - smoothstep(100.0, 160.0, tp))
	mat_nuvem.set_shader_parameter("cobertura", cob)
	mat_nuvem.set_shader_parameter("brilho", float(sim.get_param(3)))
	mat_nuvem.set_shader_parameter("fade", smoothstep(30.0, 110.0, alt))
	nuvens.visible = cob > 0.01 and alt > 30.0
	atualizar_chunks()
	t_sim += delta
	if t_sim >= 0.1:
		if vel > 0.0:
			sim.avancar(minf(t_sim, 0.2) * vel * float(UNIDS[unid][1]))
		t_sim = 0.0
		desenhar()
	t_ui += delta
	if t_ui >= 0.25:
		t_ui = 0.0
		var vida := int(sim.num_entidades()) > 0
		if vida and not tinha_vida:
			aviso = "A vida surgiu!"
		tinha_vida = vida
		status.text = "%s\nTempo %dx %s | FPS %d | Altura %.1f\n%s" % [sim.status(), int(vel), UNIDS[unid][0], Engine.get_frames_per_second(), alt, aviso]
	t_save += delta
	if t_save > 60.0:
		t_save = 0.0
		salvar()
