// Draws the room of the VR page (vr.js) with WebGL: a floor, the panel with Ruin's drawing on it, the controllers and
// hands, their laser beams and the cursor. Colors are premultiplied by their alpha throughout.
//
// The panel shows in one of two ways. With WebXR Layers the drawing goes to the headset's compositor as a layer of its
// own, sampled once at the display's resolution, which keeps text sharp; the room is a layer over it with a hole cut
// where the panel is, so hands and beams still pass in front. Without them the room draws the panel itself.

export const add = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
export const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
export const scaled = (a, s) => [a[0] * s, a[1] * s, a[2] * s];
export const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const length = (a) => Math.hypot(a[0], a[1], a[2]);
export const unit = (a) => scaled(a, 1 / (length(a) || 1));
export const mix = (a, b, t) => add(a, scaled(sub(b, a), t));

// The quaternion (x, y, z, w) that turns the axes to `right`, `up` and `out`.
export function quaternion(right, up, out) {
  const [a, b, c] = [right[0], up[1], out[2]];
  const q = [1 + a - b - c, 1 - a + b - c, 1 - a - b + c, 1 + a + b + c].map((v) => Math.sqrt(Math.max(0, v)) / 2);
  return {
    x: Math.sign(up[2] - out[1] || 1) * q[0],
    y: Math.sign(out[0] - right[2] || 1) * q[1],
    z: Math.sign(right[1] - up[0] || 1) * q[2],
    w: q[3],
  };
}

const matrix = (x, y, z, at) => new Float32Array([...x, 0, ...y, 0, ...z, 0, ...at, 1]);

// Vertices are in a unit square (z 0) or a unit shape; `size` says how big it is in meters, for corners and edges.
const FLAT_VERTEX = `#version 300 es
layout(location = 0) in vec3 corner;
uniform mat4 projection, view, model;
uniform vec2 size;
out vec2 at;
void main() {
  at = corner.xy * size;
  gl_Position = projection * view * model * vec4(corner, 1.0);
}`;
const FLAT_FRAGMENT = `#version 300 es
precision highp float;
in vec2 at;
uniform vec2 size;
uniform float radius, turn;
uniform int kind;
uniform vec4 color, picked;
uniform sampler2D picture;
out vec4 result;
void main() {
  vec2 q = abs(at) - size * 0.5 + radius;
  float edge = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - radius;
  float inside = clamp(0.5 - edge / max(fwidth(edge), 1e-6), 0.0, 1.0);
  if (inside < 0.004) discard;
  if (kind == 0) {
    // The panel: the part of the picture that's in view, whose first row is the top one, on white.
    vec2 uv = picked.xy + vec2(at.x / size.x + 0.5, 0.5 - at.y / size.y) * picked.zw;
    vec4 c = texture(picture, uv);
    result = vec4(c.rgb + 1.0 - c.a, 1.0) * inside;
  } else if (kind == 1) {
    result = vec4(0.0, 0.0, 0.0, inside);
  } else if (kind == 2) {
    // The cursor: a bright dot in a dark rim, seen on any color, and an arc around it that fills as a look presses.
    float r = length(at) / (size.x * 0.5), soft = fwidth(r);
    float spot = 1.0 - smoothstep(0.42 - soft, 0.42, r), rim = 1.0 - smoothstep(0.58 - soft, 0.58, r);
    float angle = fract(atan(at.x, at.y) / 6.2831853 + 1.0);
    float arc = step(angle, turn) * smoothstep(0.72 - soft, 0.72, r) * (1.0 - smoothstep(1.0 - soft, 1.0, r));
    result = color * max(spot, arc) + vec4(0.0, 0.0, 0.0, 0.6) * rim * (1.0 - spot);
  } else {
    result = color * inside;
  }
}`;
const SOLID_VERTEX = `#version 300 es
layout(location = 0) in vec3 corner;
uniform mat4 projection, view, model;
out vec3 at, local;
void main() {
  local = corner;
  vec4 p = model * vec4(corner, 1.0);
  at = p.xyz;
  gl_Position = projection * view * p;
}`;
const SOLID_FRAGMENT = `#version 300 es
precision highp float;
in vec3 at, local;
uniform vec4 color;
uniform float fade;
uniform int kind;
out vec4 result;
void main() {
  if (kind == 1) {
    // The floor: lines a meter apart, gone in the distance.
    vec2 g = abs(fract(at.xz - 0.5) - 0.5) / fwidth(at.xz);
    float line = 1.0 - min(min(g.x, g.y), 1.0);
    float far = 1.0 - smoothstep(2.0, 9.0, length(at.xz));
    result = color * line * far;
    return;
  }
  vec3 normal = normalize(cross(dFdx(at), dFdy(at)));
  float light = fade > 0.0 ? 1.0 : 0.55 + 0.45 * abs(normal.y);
  // A beam fades toward its end.
  result = vec4(color.rgb * light, color.a) * (1.0 - fade * -local.z);
}`;
const COPY_VERTEX = `#version 300 es
out vec2 uv;
uniform vec4 picked;
void main() {
  vec2 p = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0;
  uv = picked.xy + vec2(p.x, 1.0 - p.y) * picked.zw;
  gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}`;
const COPY_FRAGMENT = `#version 300 es
precision highp float;
in vec2 uv;
uniform sampler2D picture;
out vec4 result;
void main() {
  vec4 c = texture(picture, uv);
  result = vec4(c.rgb + 1.0 - c.a, 1.0);
}`;

export class Scene {
  constructor(gl) {
    this.gl = gl;
    this.flat = program(gl, FLAT_VERTEX, FLAT_FRAGMENT);
    this.solid = program(gl, SOLID_VERTEX, SOLID_FRAGMENT);
    this.copy = program(gl, COPY_VERTEX, COPY_FRAGMENT);
    this.square = shape(gl, [-0.5, -0.5, 0, 0.5, -0.5, 0, -0.5, 0.5, 0, 0.5, 0.5, 0], [0, 1, 2, 2, 1, 3]);
    this.ball = ball(gl);
    this.stick = stick(gl);
    this.empty = gl.createVertexArray();
    this.picture = null;
    this.size = [0, 0];
    this.sharpest = gl.getExtension("EXT_texture_filter_anisotropic");
    // Drawn into for a layer, whose own texture takes no antialiasing, then copied there.
    this.eye = { size: [0, 0], frame: gl.createFramebuffer(), color: gl.createRenderbuffer(), depth: gl.createRenderbuffer() };
    this.out = gl.createFramebuffer();
  }

  // Takes a new drawing of Ruin's: an ImageBitmap, or RGBA pixels.
  setPicture({ width, height, bitmap, pixels }) {
    const { gl } = this;
    if (this.size[0] !== width || this.size[1] !== height) {
      gl.deleteTexture(this.picture);
      this.picture = gl.createTexture();
      this.size = [width, height];
      gl.bindTexture(gl.TEXTURE_2D, this.picture);
      gl.texStorage2D(gl.TEXTURE_2D, 1 + Math.floor(Math.log2(Math.max(width, height))), gl.RGBA8, width, height);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      if (this.sharpest) gl.texParameterf(gl.TEXTURE_2D, this.sharpest.TEXTURE_MAX_ANISOTROPY_EXT, 8);
    }
    gl.bindTexture(gl.TEXTURE_2D, this.picture);
    if (bitmap) {
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, gl.RGBA, gl.UNSIGNED_BYTE, bitmap);
      bitmap.close();
    } else {
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, width, height, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
    }
    gl.generateMipmap(gl.TEXTURE_2D);
  }

  // Copies the part of the picture in view, `picked`, into a layer's texture.
  copyTo(image, picked) {
    const { gl } = this;
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.out);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, image.colorTexture, 0);
    const v = image.viewport;
    gl.viewport(v.x, v.y, v.width, v.height);
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    this.use(this.copy);
    gl.uniform4f(this.now.picked, ...picked);
    gl.bindTexture(gl.TEXTURE_2D, this.picture);
    gl.bindVertexArray(this.empty);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.bindVertexArray(null);
  }

  // Draws `room` for one eye into a layer's texture `image`.
  eyeTo(image, projection, view, room) {
    const { gl, eye } = this;
    const v = image.viewport;
    if (eye.size[0] !== v.width || eye.size[1] !== v.height) {
      eye.size = [v.width, v.height];
      gl.bindFramebuffer(gl.FRAMEBUFFER, eye.frame);
      for (const [buffer, format, attachment] of [[eye.color, gl.RGBA8, gl.COLOR_ATTACHMENT0],
        [eye.depth, gl.DEPTH_COMPONENT24, gl.DEPTH_ATTACHMENT]]) {
        gl.bindRenderbuffer(gl.RENDERBUFFER, buffer);
        gl.renderbufferStorageMultisample(gl.RENDERBUFFER, 4, format, v.width, v.height);
        gl.framebufferRenderbuffer(gl.FRAMEBUFFER, attachment, gl.RENDERBUFFER, buffer);
      }
    }
    this.draw(eye.frame, { x: 0, y: 0, width: v.width, height: v.height }, projection, view, room);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, this.out);
    gl.framebufferTexture2D(gl.DRAW_FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, image.colorTexture, 0);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, eye.frame);
    gl.blitFramebuffer(0, 0, v.width, v.height, v.x, v.y, v.x + v.width, v.y + v.height, gl.COLOR_BUFFER_BIT, gl.NEAREST);
    gl.invalidateFramebuffer(gl.READ_FRAMEBUFFER, [gl.COLOR_ATTACHMENT0, gl.DEPTH_ATTACHMENT]);
  }

  // Draws the room from one eye into the part `v` of `frame`. `room`: `sky` (null shows what's behind, the real room),
  // `panel`, whether it's a `hole`, the `picked` part of the picture, the grab `bar`, `solids`, `beams` and `cursors`.
  draw(frame, v, projection, view, room) {
    const { gl } = this;
    gl.bindFramebuffer(gl.FRAMEBUFFER, frame);
    gl.viewport(v.x, v.y, v.width, v.height);
    gl.enable(gl.SCISSOR_TEST);
    gl.scissor(v.x, v.y, v.width, v.height);
    gl.clearColor(...(room.sky ?? [0, 0, 0, 0]));
    gl.depthMask(true);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.disable(gl.SCISSOR_TEST);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LEQUAL);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    const eye = (p) => {
      this.use(p);
      gl.uniformMatrix4fv(this.now.projection, false, projection);
      gl.uniformMatrix4fv(this.now.view, false, view);
    };
    eye(this.solid);
    if (room.sky) {
      gl.uniform1i(this.now.kind, 1);
      this.mesh(this.square, matrix([24, 0, 0], [0, 0, 24], [0, 1, 0], [0, room.floor, 0]), [0.35, 0.4, 0.6, 0.6]);
    }
    gl.uniform1i(this.now.kind, 0);
    for (const s of room.solids) this.mesh(s.ball ? this.ball : this.stick, s.model, s.color);

    eye(this.flat);
    const { panel } = room;
    if (panel && this.picture) {
      const wide = panel.width * panel.scale, high = panel.height * panel.scale;
      if (room.hole) gl.blendFunc(gl.ZERO, gl.ONE_MINUS_SRC_ALPHA);
      gl.bindTexture(gl.TEXTURE_2D, this.picture);
      gl.uniform4f(this.now.picked, ...room.picked);
      this.flatShape(room.hole ? 1 : 0, panel, panel.center, wide, high, 24 * panel.scale, [1, 1, 1, 1]);
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      const { bar } = room;
      if (bar) {
        const tall = bar.height * panel.scale;
        this.flatShape(3, panel, bar.center, bar.width * panel.scale, tall, tall / 2, bar.color);
      }
    }
    gl.depthMask(false);
    eye(this.solid);
    gl.uniform1i(this.now.kind, 0);
    for (const b of room.beams) this.mesh(this.stick, b.model, b.color, 1);
    eye(this.flat);
    for (const c of room.cursors) this.flatShape(2, panel, c.center, c.size, c.size, c.size / 2, [1, 1, 1, 1], c.turn);
    gl.depthMask(true);
  }

  use(p) {
    this.now = p.at;
    this.gl.useProgram(p.program);
  }

  // A rounded rectangle of a `kind` (see the shader), facing as the panel does.
  flatShape(kind, panel, center, wide, high, radius, color, turn = 0) {
    const { gl, now } = this;
    gl.uniform1i(now.kind, kind);
    gl.uniform2f(now.size, wide, high);
    gl.uniform1f(now.radius, radius);
    gl.uniform1f(now.turn, turn);
    gl.uniform4f(now.color, ...color);
    this.triangles(this.square, matrix(scaled(panel.right, wide), scaled(panel.up, high), panel.out, center));
  }

  mesh(mesh, model, color, fade = 0) {
    this.gl.uniform4f(this.now.color, ...color);
    this.gl.uniform1f(this.now.fade, fade);
    this.triangles(mesh, model);
  }

  triangles(mesh, model) {
    const { gl } = this;
    gl.uniformMatrix4fv(this.now.model, false, model);
    gl.bindVertexArray(mesh.array);
    gl.drawElements(gl.TRIANGLES, mesh.count, gl.UNSIGNED_SHORT, 0);
    gl.bindVertexArray(null);
  }
}

// A ball of `radius` at `at`.
export const ballAt = (at, radius) => matrix([radius, 0, 0], [0, radius, 0], [0, 0, radius], at);

// A stick `thick` meters thick from `from` to `to`.
export function stickAt(from, to, thick) {
  const back = sub(from, to);
  const z = unit(back);
  const x = unit(cross(Math.abs(z[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0], z));
  return matrix(scaled(x, thick), scaled(cross(z, x), thick), back, from);
}

function program(gl, vertex, fragment) {
  const program = gl.createProgram();
  for (const [type, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]]) {
    const shader = gl.createShader(type);
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    gl.attachShader(program, shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) || "a shader failed");
  }
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) || "a shader failed");
  const at = {};
  for (let i = 0; i < gl.getProgramParameter(program, gl.ACTIVE_UNIFORMS); i++) {
    const { name } = gl.getActiveUniform(program, i);
    at[name] = gl.getUniformLocation(program, name);
  }
  return { program, at };
}

function shape(gl, points, indices) {
  const array = gl.createVertexArray();
  gl.bindVertexArray(array);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(points), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 0, 0);
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(indices), gl.STATIC_DRAW);
  gl.bindVertexArray(null);
  return { array, count: indices.length };
}

// Points around rings, joined into triangles.
function rings(gl, points, around, along) {
  const indices = [];
  for (let j = 0; j < along; j++) {
    for (let i = 0; i < around; i++) {
      const a = j * (around + 1) + i, b = a + around + 1;
      indices.push(a, b, a + 1, a + 1, b, b + 1);
    }
  }
  return shape(gl, points, indices);
}

// A ball of radius 1.
function ball(gl) {
  const points = [];
  for (let j = 0; j <= 8; j++) {
    for (let i = 0; i <= 12; i++) {
      const a = (i / 12) * 2 * Math.PI, b = (j / 8) * Math.PI;
      points.push(Math.sin(b) * Math.cos(a), Math.cos(b), Math.sin(b) * Math.sin(a));
    }
  }
  return rings(gl, points, 12, 8);
}

// A round stick 1 thick, from 0 to -1 along z, with ends.
function stick(gl) {
  const points = [];
  for (const [r, z] of [[0, 0], [0.5, 0], [0.5, -1], [0, -1]]) {
    for (let i = 0; i <= 10; i++) {
      const a = (i / 10) * 2 * Math.PI;
      points.push(r * Math.cos(a), r * Math.sin(a), z);
    }
  }
  return rings(gl, points, 10, 3);
}
