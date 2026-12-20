extends Node2D
## One working location: Coriolis station + player ship.
## Wireframe (green on black), starfield, flight via elite_app --wire (TCP 47891).

const GREEN := Color(0.0, 1.0, 0.0)
const DIM := Color(0.0, 0.6, 0.0)
const PORT := 47891
const Data = preload("res://data.gd")

var peer: StreamPeerTCP
var buf := ""
var st: Dictionary = {}
var stars: Array = []
var send_t := 0.0
var mouse_hold := false
var last_msg := ""

func _ready() -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = 12345
	for i in 220:
		stars.append(Vector2(rng.randf_range(0.0, 1920.0), rng.randf_range(0.0, 794.0)))
	peer = StreamPeerTCP.new()
	peer.connect_to_host("127.0.0.1", PORT)

func _send(line: String) -> void:
	if peer and peer.get_status() == StreamPeerTCP.STATUS_CONNECTED:
		peer.put_data((line + "\n").to_utf8_buffer())

func _process(delta: float) -> void:
	if not peer:
		return
	if peer.get_status() == StreamPeerTCP.STATUS_CONNECTING:
		return
	if peer.get_status() != StreamPeerTCP.STATUS_CONNECTED:
		peer.connect_to_host("127.0.0.1", PORT)
		return
	# drain replies
	var avail: int = peer.get_available_bytes()
	if avail > 0:
		var data: PackedByteArray = peer.get_data(avail)[1]
		buf += data.get_string_from_utf8()
		while buf.contains("\n"):
			var line := buf.substr(0, buf.find("\n"))
			buf = buf.substr(buf.find("\n") + 1)
			_parse(line)
	# flight input, 20 Hz
	send_t += delta
	if send_t >= 0.05:
		send_t = 0.0
		var roll := 0
		var pitch := 0
		var accel := 0
		if Input.is_key_pressed(KEY_LEFT):
			roll = -8
		if Input.is_key_pressed(KEY_RIGHT):
			roll = 8
		if Input.is_key_pressed(KEY_UP):
			pitch = 48
		if Input.is_key_pressed(KEY_DOWN):
			pitch = -48
		if Input.is_key_pressed(KEY_W):
			accel = 1
		if Input.is_key_pressed(KEY_S):
			accel = -1
		if mouse_hold:
			var m := get_global_mouse_position()
			var c := Vector2(960.0, 397.0)
			if m.x > c.x + 30.0:
				roll = 8
			elif m.x < c.x - 30.0:
				roll = -8
			if m.y > c.y + 30.0:
				pitch = -48
			elif m.y < c.y - 30.0:
				pitch = 48
		if roll != 0 or pitch != 0 or accel != 0:
			_send("flight %d %d %d" % [roll, pitch, accel])
		_send("state")
	queue_redraw()

func _parse(line: String) -> void:
	if line.begins_with("STATE "):
		for part in line.trim_prefix("STATE ").split(" "):
			var kv := part.split("=", true, 2)
			if kv.size() == 2:
				st[kv[0]] = kv[1]
	elif line != "":
		last_msg = line

func _input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT:
		mouse_hold = event.pressed
	if event is InputEventKey and event.pressed and not event.echo:
		match event.keycode:
			KEY_SPACE: _send("fire")
			KEY_D: _send("dock")
			KEY_F1: _send("launch")
			KEY_M: _send("missile")
			KEY_E: _send("ecm")
			KEY_T: _send("tick")
			KEY_R: _send("repair")

func _station() -> Vector3:
	var s: String = str(st.get("station", "60,30,320"))
	var p := s.split(",")
	if p.size() == 3:
		return Vector3(p[0].to_int(), p[1].to_int(), p[2].to_int())
	return Vector3(60, 30, 320)

func _draw_wireframe(verts: Array, edges: Array, centre: Vector2, scale: float) -> void:
	var pts: Array[Vector2] = []
	for v in verts:
		pts.append(centre + Vector2(v.x, -v.y) * scale)
	for e in edges:
		draw_line(pts[e[0]], pts[e[1]], GREEN, 2.0)

func _draw() -> void:
	# starfield
	for s in stars:
		draw_line(s, s + Vector2(1, 1), DIM, 1.0)
	# planet horizon (bottom of viewport)
	draw_line(Vector2(0, 794), Vector2(1920, 794), DIM, 1.0)
	# station wireframe, projected from approach state
	var a := _station()
	var sc := 900.0 / maxf(float(a.z) + 200.0, 1.0)
	var centre := Vector2(960.0 + a.x * 3.0, 397.0 + a.y * 3.0)
	_draw_wireframe(Data.CORIOLIS_V, Data.CORIOLIS_E, centre, sc)
	# crosshair (fixed centre)
	var c := Vector2(960.0, 397.0)
	draw_line(c + Vector2(-26, 0), c + Vector2(-9, 0), GREEN, 2.0)
	draw_line(c + Vector2(9, 0), c + Vector2(26, 0), GREEN, 2.0)
	draw_line(c + Vector2(0, -26), c + Vector2(0, -9), GREEN, 2.0)
	draw_line(c + Vector2(0, 9), c + Vector2(0, 26), GREEN, 2.0)
	_draw_console()
	# last server message
	draw_string(ThemeDB.fallback_font, Vector2(960, 780), last_msg, HORIZONTAL_ALIGNMENT_CENTER, -1, 18, GREEN)

func _vbar(x: float, y: float, label: String, value: float, mx: float) -> void:
	draw_string(ThemeDB.fallback_font, Vector2(x, y), label, HORIZONTAL_ALIGNMENT_LEFT, -1, 16, GREEN)
	var r := Rect2(x + 8, y + 14, 14, 70)
	draw_rect(r, GREEN, false, 1.0)
	var fh: float = 70.0 * clampf(value / maxf(mx, 1.0), 0.0, 1.0)
	if fh > 0.0:
		draw_rect(Rect2(x + 9, y + 84.0 - fh, 12, fh), GREEN)

func _draw_console() -> void:
	var top := 794.0
	draw_line(Vector2(0, top), Vector2(1920, top), GREEN, 1.0)
	var energy := float(str(st.get("energy", "255")))
	var shield := float(str(st.get("shield", "255")))
	var hull := float(str(st.get("hull", "255")))
	var fuel := float(str(st.get("fuel", "70")))
	var speed := float(str(st.get("speed", "0")))
	# left: FU CT AL FS AS LT
	_vbar(12, top + 10, "FU", fuel, 70)
	_vbar(72, top + 10, "CT", 20, 100)
	_vbar(132, top + 10, "AL", 900 - speed * 10, 1000)
	_vbar(192, top + 10, "FS", shield, 255)
	_vbar(252, top + 10, "AS", shield, 255)
	_vbar(312, top + 10, "LT", 0, 100)
	# energy banks 1-4
	for i in 4:
		_vbar(12 + i * 60, top + 130, str(i), clampf(energy - 63.0 * (3 - i), 0.0, 63.0), 63.0)
	# centre: 3D scanner
	var sc := Vector2(960, top + 110)
	draw_arc(sc, 90, 0, TAU, 32, GREEN, 1.0)
	draw_arc(sc, 45, 0, TAU, 24, DIM, 1.0)
	draw_line(sc + Vector2(-90, 0), sc + Vector2(90, 0), DIM, 1.0)
	draw_line(sc + Vector2(0, -90), sc + Vector2(0, 90), DIM, 1.0)
	var a := _station()
	draw_line(sc + Vector2(a.x / 2, a.y / 2) + Vector2(-4, 0), sc + Vector2(a.x / 2, a.y / 2) + Vector2(4, 0), GREEN, 2.0)
	draw_line(sc + Vector2(a.x / 2, a.y / 2) + Vector2(0, -4), sc + Vector2(a.x / 2, a.y / 2) + Vector2(0, 4), GREEN, 2.0)
	# right: SP RL DC + compass
	_vbar(1520, top + 10, "SP", speed, 32)
	_vbar(1580, top + 10, "RL", 0, 255)
	_vbar(1640, top + 10, "DC", 0, 255)
	var comp := Vector2(1780, top + 55)
	draw_arc(comp, 30, 0, TAU, 24, GREEN, 1.0)
	draw_line(comp + Vector2(a.x / 4, a.y / 4) + Vector2(-3, 0), comp + Vector2(a.x / 4, a.y / 4) + Vector2(3, 0), GREEN, 2.0)
	draw_line(comp + Vector2(a.x / 4, a.y / 4) + Vector2(0, -3), comp + Vector2(a.x / 4, a.y / 4) + Vector2(0, 3), GREEN, 2.0)
	draw_string(ThemeDB.fallback_font, Vector2(1520, top + 105), "E %d S %d H %d  sys %s  %s" % [int(energy), int(shield), int(hull), str(st.get("system", "7")), "DOCKED" if str(st.get("docked", "0")) == "1" else "FREE FLIGHT"], HORIZONTAL_ALIGNMENT_LEFT, -1, 18, GREEN)
	draw_string(ThemeDB.fallback_font, Vector2(1520, top + 130), "station x=%d y=%d range=%d  dock: D" % [int(a.x), int(a.y), int(a.z)], HORIZONTAL_ALIGNMENT_LEFT, -1, 18, GREEN)
	draw_string(ThemeDB.fallback_font, Vector2(12, top + 215), "Arrows/W/S flight  mouse-hold steer  Space fire  D dock  F1 launch", HORIZONTAL_ALIGNMENT_LEFT, -1, 16, DIM)
