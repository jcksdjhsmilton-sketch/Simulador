extends Node3D

const R := 100.0
const POR := 25
const SAVE := "user://save.dat"
const NOMES := ["Olhar", "Molécula", "Célula", "Animal", "Planta", "Árvore", "Fungo", "Alien"]

var sim: Object
var cam: Camera3D
var mms := []
var chunks := {}
var centros := []
var terra: ShaderMaterial
var lua: MeshInstance3D
var status: Label
var aviso := ""
var menu: Control
var hud: Control
var painel: PanelContainer
var seed_edit: LineEdit
var sliders := []
var lua_btn: CheckButton
var ativo := false
var seed_atual := 0
var vel := 1.0
var ferramenta := 0
var yaw := 0.0
var pitch := 0.3
var alt := 180.0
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
	criar_cena()
	criar_ui()
	if "--smoke" in OS.get_cmdline_user_args():
		smoke()

func smoke() -> void:
	comecar(42)
	sim.set_param(2, 4000.0)
	sim.set_param(3, 0.3)
	for i in 700:
		sim.avancar(1.0)
	for i in 200:
		sim.semear(Vector3(randf() - 0.5, randf() - 0.5, randf() - 0.5).normalized(), 1 + i % 6)
	sim.avancar(2.0)
	atualizar_chunks()
	desenhar()
	var ok := chunks.size() > 0 and int(sim.num_entidades()) > 0
	print("SMOKE OK" if ok else "SMOKE FALHOU")
	ativo = false
	get_tree().quit(0 if ok else 1)

# ---------- cena ----------
func ruido(tipo: int, freq: float) -> NoiseTexture2D:
	var n := FastNoiseLite.new()
	n.noise_type = tipo
	n.frequency = freq
	n.cellular_return_type = FastNoiseLite.RETURN_DISTANCE2_SUB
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

func criar_cena() -> void:
	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color(0.04, 0.035, 0.09)
	var we := WorldEnvironment.new()
	we.environment = env
	add_child(we)
	cam = Camera3D.new()
	cam.near = 0.5
	cam.far = 3000.0
	add_child(cam)

	terra = material("""shader_type spatial;
render_mode unshaded;
uniform sampler2D manchas : filter_linear_mipmap, repeat_enable;
uniform sampler2D rachas : filter_linear_mipmap, repeat_enable;
uniform float atm = 1.0;
varying vec3 p;
varying vec3 nm;
void vertex() { p = VERTEX; nm = NORMAL; }
void fragment() {
	vec2 uv = p.xy + p.z * vec2(0.71, 0.53);
	vec3 c = COLOR.rgb;
	if (c.b > c.r + 0.15) {
		c = mix(c, vec3(0.42, 0.66, 0.66), 0.55);
		float n = texture(manchas, uv * 0.05 + vec2(TIME * 0.006)).r;
		c += (1.0 - smoothstep(0.0, 0.025, abs(n - 0.5))) * 0.12;
	} else {
		c *= 0.9 + 0.18 * smoothstep(0.48, 0.52, texture(manchas, uv * 0.03).r);
		if (c.r > c.g) {
			c *= mix(0.7, 1.0, smoothstep(0.02, 0.1, texture(rachas, uv * 0.05).r));
		}
	}
	float luz = 0.7 + 0.35 * max(dot(normalize(nm), normalize(vec3(0.6, 0.5, 0.6))), 0.0);
	float rim = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 3.0);
	c = c * luz + vec3(0.25, 0.5, 0.9) * rim * atm;
	ALBEDO = pow(c, vec3(2.2));
}""")
	terra.set_shader_parameter("manchas", ruido(FastNoiseLite.TYPE_SIMPLEX_SMOOTH, 0.02))
	terra.set_shader_parameter("rachas", ruido(FastNoiseLite.TYPE_CELLULAR, 0.04))

	var bicho := material("""shader_type spatial;
render_mode unshaded, cull_disabled;
void fragment() {
	float luz = 0.6 + 0.45 * max(dot(NORMAL, normalize(vec3(0.4, 0.6, 0.7))), 0.0);
	ALBEDO = pow(COLOR.rgb * luz, vec3(2.2));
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
	var estrelas := MeshInstance3D.new()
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
	b.pressed.connect(acao)
	pai.add_child(b)
	return b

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
	botao(vb, "Sair", func(): get_tree().quit())

	hud = Control.new()
	ui.add_child(hud)
	hud.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	hud.mouse_filter = Control.MOUSE_FILTER_IGNORE
	hud.visible = false
	status = Label.new()
	status.position = Vector2(12, 8)
	hud.add_child(status)

	var barra := HBoxContainer.new()
	hud.add_child(barra)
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
	var op := OptionButton.new()
	for nome in NOMES:
		op.add_item(nome)
	op.item_selected.connect(func(i): ferramenta = i)
	barra.add_child(op)
	botao(barra, "Planeta", func(): painel.visible = not painel.visible)
	botao(barra, "+", func(): zoom(0.8))
	botao(barra, "-", func(): zoom(1.25))
	botao(barra, "Salvar", salvar)
	botao(barra, "Menu", voltar)
	barra.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_WIDE, Control.PRESET_MODE_MINSIZE, 8)
	barra.grow_vertical = Control.GROW_DIRECTION_BEGIN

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
		s.min_value = p[2]
		s.max_value = p[3]
		s.step = (p[3] - p[2]) / 200.0
		s.value_changed.connect(func(v): sim.set_param(p[0], v))
		pv.add_child(s)
		sliders.append([p[0], s])
	lua_btn = CheckButton.new()
	lua_btn.text = "Lua"
	lua_btn.toggled.connect(func(on): sim.set_param(1, 1.0 if on else 0.0))
	pv.add_child(lua_btn)
	painel.set_anchors_and_offsets_preset(Control.PRESET_TOP_RIGHT, Control.PRESET_MODE_MINSIZE, 8)
	painel.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	painel.visible = false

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
	for c in chunks.values():
		c.n.queue_free()
	chunks.clear()
	for p in sliders:
		p[1].set_value_no_signal(sim.get_param(p[0]))
	lua_btn.set_pressed_no_signal(sim.get_param(1) > 0.5)
	vel = 1.0
	alt = 180.0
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
	ativo = false
	hud.visible = false
	menu.visible = true

func _notification(o: int) -> void:
	if o == NOTIFICATION_WM_CLOSE_REQUEST:
		salvar()

func dir_cam() -> Vector3:
	return Vector3(cos(pitch) * sin(yaw), sin(pitch), cos(pitch) * cos(yaw))

func zoom(f: float) -> void:
	alt = clampf(alt * f, 12.0, 350.0)

func _unhandled_input(e: InputEvent) -> void:
	if not ativo:
		return
	if e is InputEventMouseButton:
		if e.button_index == MOUSE_BUTTON_WHEEL_UP and e.pressed:
			zoom(0.88)
		elif e.button_index == MOUSE_BUTTON_WHEEL_DOWN and e.pressed:
			zoom(1.14)
		elif e.button_index == MOUSE_BUTTON_LEFT:
			if e.pressed:
				arrasto = 0.0
			elif arrasto < 10.0 and ferramenta > 0:
				semear(e.position)
	elif e is InputEventMouseMotion and e.button_mask & MOUSE_BUTTON_MASK_LEFT:
		arrasto += e.relative.length()
		var k := 0.005 * clampf(alt / 180.0, 0.06, 1.0)
		yaw -= e.relative.x * k
		pitch = clampf(pitch + e.relative.y * k, -1.45, 1.45)

func semear(tela: Vector2) -> void:
	var o := cam.project_ray_origin(tela)
	var d := cam.project_ray_normal(tela)
	var b := o.dot(d)
	var h := b * b - o.length_squared() + 102.0 * 102.0
	if h < 0.0:
		return
	var r: int = sim.semear((o + d * (-b - sqrt(h))).normalized(), ferramenta - 1)
	aviso = ["Vida criada", "Limite de população", "Lugar ruim para esse tipo"][r]

func atualizar_chunks() -> void:
	var d := dir_cam()
	var lim := cos(acos(R / (R + alt)) + 0.42)
	var ver := int(sim.get_estado(5))
	var quer := []
	for i in 384:
		var k: float = centros[i].dot(d)
		if k >= lim:
			if not chunks.has(i) or chunks[i].v != ver:
				quer.append([k + (1.0 if not chunks.has(i) else 0.0), i])
		elif k < lim - 0.1 and chunks.has(i):
			chunks[i].n.queue_free()
			chunks.erase(i)
	quer.sort_custom(func(a, b): return a[0] > b[0])
	for j in mini(quer.size(), 6):
		criar_chunk(quer[j][1], ver)

func criar_chunk(i: int, ver: int) -> void:
	sim.gerar_chunk(i / 64, i % 8, (i / 8) % 8)
	var a := []
	a.resize(Mesh.ARRAY_MAX)
	a[Mesh.ARRAY_VERTEX] = sim.chunk_verts()
	a[Mesh.ARRAY_NORMAL] = sim.chunk_normais()
	a[Mesh.ARRAY_COLOR] = sim.chunk_cores()
	a[Mesh.ARRAY_INDEX] = sim.chunk_indices()
	var m := ArrayMesh.new()
	m.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, a)
	if not chunks.has(i):
		var no := MeshInstance3D.new()
		no.material_override = terra
		add_child(no)
		chunks[i] = {"n": no, "v": ver}
	chunks[i].n.mesh = m
	chunks[i].v = ver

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
	if not ativo:
		yaw += delta * 0.05
	var d := dir_cam()
	var norte := Vector3(-sin(pitch) * sin(yaw), cos(pitch), -sin(pitch) * cos(yaw))
	var tilt := lerpf(0.6, 0.0, clampf(alt / 120.0, 0.0, 1.0))
	cam.position = d * R + (d * cos(tilt) - norte * sin(tilt)) * alt
	cam.look_at(d * R, norte)
	t_lua += delta * 0.1
	lua.position = Vector3(cos(t_lua), 0.2, sin(t_lua)) * 420.0
	lua.visible = ativo and sim.get_param(1) > 0.5
	if not ativo:
		return
	terra.set_shader_parameter("atm", clampf((alt - 40.0) / 150.0, 0.0, 1.0))
	atualizar_chunks()
	t_sim += delta
	if t_sim >= 0.1:
		if vel > 0.0:
			sim.avancar(minf(t_sim, 0.2) * vel)
		t_sim = 0.0
		desenhar()
	t_ui += delta
	if t_ui >= 0.25:
		t_ui = 0.0
		status.text = "%s\nVelocidade %dx | FPS %d\n%s" % [sim.status(), int(vel), Engine.get_frames_per_second(), aviso]
	t_save += delta
	if t_save > 60.0:
		t_save = 0.0
		salvar()
