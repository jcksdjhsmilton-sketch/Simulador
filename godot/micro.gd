extends Node3D
# Mundo microscópico: um mapa só de água com moléculas e células ampliadas.
# Entra pelo botão "Microscópio" (ou zoom máximo sobre a água); sai pelo botão ou afastando o zoom.
# Fica longe do planeta (OFS) e só usa a câmera e a simulação do jogo principal.

const R := 100.0
const POR := 25
const MS := 5.0
const OFS := Vector3(6000.0, 0.0, 0.0)
const LIM := 60.0
const MIN_ALT := 3.0
const MAX_ALT := 45.0
const BICHO := """shader_type spatial;
render_mode unshaded, cull_disabled;
void fragment() {
	vec3 n = normalize(NORMAL);
	vec3 l = normalize(vec3(0.3, 0.8, 0.5));
	float luz = 0.65 + 0.4 * max(dot(n, l), 0.0);
	float rim = pow(1.0 - clamp(dot(n, VIEW), 0.0, 1.0), 2.0);
	float spec = pow(max(dot(reflect(-l, n), VIEW), 0.0), 24.0);
	ALBEDO = pow(COLOR.rgb * luz + vec3(0.18) * rim + vec3(0.5) * spec, vec3(2.2));
}"""

var pai = null
var ativo := false
var raiz: Node3D
var agua: MeshInstance3D
var mm_mol: MultiMesh
var mm_cel: MultiMesh
var botao: Button
var mdir := Vector3(0, 1, 0)
var mt1 := Vector3(1, 0, 0)
var mt2 := Vector3(0, 0, 1)
var fx := 0.0
var fz := 0.0
var malt := 16.0
var mtilt := 0.9
var t_micro := 0.0
var t_des := 0.0
var alt_salva := 20.0
var yaw_salvo := 0.0
var pitch_salvo := 0.0
var arrasto := 0.0
var pal_mol := [Color(1.0, 0.6, 0.65), Color(0.95, 0.8, 0.3), Color(0.55, 0.65, 0.8), Color(1.0, 1.0, 1.0), Color(0.7, 0.82, 0.4)]

func _ruido(tipo: int, freq: float, ret: int = FastNoiseLite.RETURN_DISTANCE2_SUB) -> NoiseTexture2D:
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

func _ready() -> void:
	pai = get_parent()
	process_priority = 100
	raiz = Node3D.new()
	raiz.position = OFS
	raiz.visible = false
	add_child(raiz)

	var pm := PlaneMesh.new()
	pm.size = Vector2(900, 900)
	agua = MeshInstance3D.new()
	agua.mesh = pm
	var sm := ShaderMaterial.new()
	sm.shader = load("res://micro.gdshader") as Shader
	sm.set_shader_parameter("ondas", _ruido(FastNoiseLite.TYPE_SIMPLEX_SMOOTH, 0.03))
	sm.set_shader_parameter("fino", _ruido(FastNoiseLite.TYPE_SIMPLEX_SMOOTH, 0.08))
	sm.set_shader_parameter("pontos", _ruido(FastNoiseLite.TYPE_CELLULAR, 0.04, FastNoiseLite.RETURN_DISTANCE))
	sm.set_shader_parameter("origem", OFS)
	agua.material_override = sm
	raiz.add_child(agua)

	var bs := Shader.new()
	bs.code = BICHO
	var bm := ShaderMaterial.new()
	bm.shader = bs
	var c := Color(0.9, 0.9, 0.9)
	var f_mol := [[Vector3.ZERO, Vector3(0.22, 0.22, 0.22), Color(1, 1, 1)], [Vector3(0.28, 0.08, 0.0), Vector3(0.12, 0.12, 0.12), c]]
	var f_cel := [
		[Vector3.ZERO, Vector3(0.5, 0.32, 0.45), c],
		[Vector3(0.08, 0.27, 0.02), Vector3(0.18, 0.12, 0.18), Color(0.55, 0.42, 0.32)],
		[Vector3(-0.25, 0.2, -0.15), Vector3(0.08, 0.06, 0.08), Color(0.75, 0.6, 0.45)],
		[Vector3(0.2, 0.18, -0.22), Vector3(0.07, 0.05, 0.07), Color(0.75, 0.6, 0.45)],
	]
	mm_mol = criar_mm(pai.malha(f_mol), bm)
	mm_cel = criar_mm(pai.malha(f_cel), bm)
	print("MICRO OK")

func criar_mm(malha: Mesh, mat: Material) -> MultiMesh:
	var mm := MultiMesh.new()
	mm.transform_format = MultiMesh.TRANSFORM_3D
	mm.use_colors = true
	mm.mesh = malha
	var no := MultiMeshInstance3D.new()
	no.multimesh = mm
	no.material_override = mat
	no.custom_aabb = AABB(Vector3(-300, -50, -300), Vector3(600, 100, 600))
	raiz.add_child(no)
	return mm

func criar_botao() -> void:
	botao = Button.new()
	botao.text = "Microscópio"
	botao.focus_mode = Control.FOCUS_NONE
	botao.custom_minimum_size = Vector2(150, 40)
	botao.pressed.connect(alternar)
	pai.hud.add_child(botao)
	botao.position = Vector2(12, 112)

func alternar() -> void:
	if ativo:
		sair()
	else:
		entrar()

func entrar() -> void:
	if not pai.ativo or ativo:
		return
	var d: Vector3 = pai.dir_cam()
	var nivel := (float(pai.sim.nivel_mar_raio()) - R) / 5.0
	if float(pai.sim.altura_em(d)) >= nivel:
		pai.aviso = "Chegue sobre a água para ver o mundo microscópico"
		return
	mdir = d
	var up := Vector3(0, 1, 0) if absf(d.y) < 0.95 else Vector3(1, 0, 0)
	mt1 = up.cross(d).normalized()
	mt2 = d.cross(mt1)
	fx = 0.0
	fz = 0.0
	malt = 16.0
	yaw_salvo = pai.yaw
	pitch_salvo = pai.pitch
	pai.alt = alt_salva
	ativo = true
	raiz.visible = true
	botao.text = "Voltar ao planeta"
	pai.cam.far = 700.0
	pai.aviso = "Mundo microscópico: escolha Molécula ou Célula e clique para criar vida"
	desenhar()

func sair() -> void:
	var dr: Vector3 = (mdir * R + mt1 * (fx / MS) + mt2 * (fz / MS)).normalized()
	pai.pitch = asin(clampf(dr.y, -1.0, 1.0))
	pai.yaw = atan2(dr.x, dr.z)
	pai.alt = 2.5
	pai.cam.far = 3000.0
	ativo = false
	raiz.visible = false
	if botao != null:
		botao.text = "Microscópio"

func zoom(f: float) -> void:
	if f > 1.0 and malt >= MAX_ALT - 0.1:
		sair()
		return
	malt = clampf(malt * f, MIN_ALT, MAX_ALT)

func dir_alvo(tela: Vector2) -> Vector3:
	var o: Vector3 = pai.cam.project_ray_origin(tela) - OFS
	var d: Vector3 = pai.cam.project_ray_normal(tela)
	if d.y > -0.01:
		return Vector3.ZERO
	var h := o + d * (-o.y / d.y)
	return (mdir * R + mt1 * (h.x / MS) + mt2 * (h.z / MS)).normalized()

func semear(tela: Vector2) -> void:
	var p := dir_alvo(tela)
	if p == Vector3.ZERO:
		return
	var r: int = pai.sim.semear(p, pai.ferramenta - 1)
	pai.aviso = ["Vida criada", "Limite de população", "Lugar ruim para esse tipo"][r]

func remover(tela: Vector2) -> void:
	var p := dir_alvo(tela)
	if p == Vector3.ZERO:
		return
	var n: int = pai.sim.remover(p, clampf(malt * 0.05, 0.4, 2.0))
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
			if e.is_action_released("usar") and pai.ferramenta > 0:
				semear(e.position)
			elif e.is_action_released("remover"):
				remover(e.position)
	elif e is InputEventMouseMotion:
		get_viewport().set_input_as_handled()
		arrasto += e.relative.length()
		if Input.is_action_pressed("inclinar"):
			mtilt = clampf(mtilt + e.relative.y * 0.005, 0.2, 1.3)
		elif Input.is_action_pressed("girar") or (pai.girar_esq and Input.is_action_pressed("usar")):
			var k := malt * 0.0017
			fx = clampf(fx - e.relative.x * k, -LIM, LIM)
			fz = clampf(fz - e.relative.y * k, -LIM, LIM)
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
		sair()
		return
	t_micro += delta
	# botões + e - mexem no zoom do jogo principal: converte para o zoom daqui
	if pai.alt != alt_salva:
		var f: float = pai.alt / alt_salva
		pai.alt = alt_salva
		zoom(f)
		if not ativo:
			return
	pai.yaw = yaw_salvo
	pai.pitch = pitch_salvo
	var v := malt * 0.9 * delta
	var foco: bool = get_viewport().gui_get_focus_owner() != null
	if pai.setas["cima"] or (not foco and Input.is_action_pressed("cima")):
		fz -= v
	if pai.setas["baixo"] or (not foco and Input.is_action_pressed("baixo")):
		fz += v
	if pai.setas["esquerda"] or (not foco and Input.is_action_pressed("esquerda")):
		fx -= v
	if pai.setas["direita"] or (not foco and Input.is_action_pressed("direita")):
		fx += v
	fx = clampf(fx, -LIM, LIM)
	fz = clampf(fz, -LIM, LIM)
	agua.position = Vector3(fx, 0.0, fz)
	var foc := OFS + Vector3(fx, 0.0, fz)
	pai.cam.position = foc + Vector3(0.0, malt * cos(mtilt), malt * sin(mtilt))
	pai.cam.near = 0.1
	pai.cam.look_at(foc, Vector3.UP)
	pai.env.background_color = Color(0.3, 0.58, 0.62)
	t_des += delta
	if t_des >= 0.1:
		t_des = 0.0
		desenhar()

func desenhar() -> void:
	var d: PackedFloat32Array = pai.sim.exportar()
	var n := mini(int(d[11]), 800)
	var mol := []
	var cel := []
	for k in n:
		var o := 12 + k * POR
		var t := int(d[o])
		if t > 1:
			continue
		var q := Vector3(d[o + 2], d[o + 3], d[o + 4]) - mdir
		var x := q.dot(mt1) * R * MS
		var z := q.dot(mt2) * R * MS
		if absf(x - fx) > 100.0 or absf(z - fz) > 100.0:
			continue
		var bob := sin(t_micro * 1.3 + float(k))
		var rumo := d[o + 8]
		if t == 0:
			var sc := MS * 0.9
			var cm: Color = pal_mol[int(fposmod(d[o + 9] * 97.0 + d[o + 10] * 31.0, 5.0))]
			mol.append([Transform3D(Basis(Vector3.UP, rumo).scaled(Vector3(sc, sc, sc)), Vector3(x, 1.0 + 0.3 * bob, z)), cm])
		else:
			var sc2 := MS * (0.8 + d[o + 15] * 0.6)
			var f := clampf(d[o + 17] * 1.8, 0.0, 1.0)
			var cc := Color(0.93, 0.52, 0.3).lerp(Color(0.95, 0.78, 0.3), f)
			cel.append([Transform3D(Basis(Vector3.UP, rumo).scaled(Vector3(sc2, sc2, sc2)), Vector3(x, 1.8 + 0.3 * bob, z)), cc])
	preencher(mm_mol, mol)
	preencher(mm_cel, cel)

func preencher(mm: MultiMesh, lista: Array) -> void:
	if mm.instance_count != lista.size():
		mm.instance_count = lista.size()
	for i in lista.size():
		mm.set_instance_transform(i, lista[i][0])
		mm.set_instance_color(i, lista[i][1])
