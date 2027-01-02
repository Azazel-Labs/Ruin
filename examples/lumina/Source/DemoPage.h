#pragma once

namespace RuinDemo
{
inline constexpr const char* Page = R"HTML(<!doctype html>
<html>
<head>
<style>
html, body { background: transparent; margin: 0; }
body { font-family: sans-serif; color: #e8ecf4; padding: 28px; display: flex; flex-wrap: wrap; gap: 24px; align-items: flex-start; }
.panel {
  width: 440px; flex-shrink: 0; padding: 20px; border-radius: 16px;
  background: rgba(18, 22, 34, 0.86);
  border: 1px solid rgba(255, 255, 255, 0.14);
  box-shadow: 0 14px 40px rgba(0, 0, 0, 0.6);
}
h1 { margin: 0 0 2px 0; font-size: 26px; }
.sub { color: #9aa4b8; font-size: 14px; margin-bottom: 12px; }
#view { display: block; width: 400px; height: 190px; border-radius: 14px; border: 2px solid #4f7cff; }
.row { display: flex; align-items: center; margin-top: 12px; }
.row > * { margin-right: 10px; }
button {
  padding: 8px 16px; border-radius: 8px; border: none; color: white; font-size: 14px;
  background-color: #3d63f0; transition: background-color 0.25s;
}
button:hover { background-color: #6b8cff; }
input {
  flex-grow: 1; padding: 7px 9px; border-radius: 8px; font-size: 14px;
  border: 1px solid #39425a; background-color: #0e121c; color: #e8ecf4;
}
.spinner {
  width: 30px; height: 30px; border-radius: 50%;
  background: conic-gradient(#4f7cff, #ff5fa2, #ffd166, #4f7cff);
  animation: spin 1.4s linear infinite;
}
@keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }
.chip { padding: 4px 10px; border-radius: 999px; font-size: 12px; }
.a { background: linear-gradient(90deg, #ff5fa2, #ffd166); color: #1a1020; }
.b { background: radial-gradient(circle, #6be3c7, #2a8f7a); color: #08201a; }
.c { border: 2px dashed #ffd166; }
.fade { opacity: 0.55; isolation: isolate; }
.d { background: #ffd166; color: #1a1020; filter: drop-shadow(0 3px 3px rgba(0, 0, 0, 0.8)); }
.e { background: linear-gradient(90deg, #ff5fa2, #6be3c7); color: #1a1020; filter: blur(1px) hue-rotate(120deg); }
.chips { position: relative; }
.glass {
  position: absolute; right: 0; top: -6px; width: 96px; height: 34px; border-radius: 12px;
  background: rgba(255, 255, 255, 0.12); border: 1px solid rgba(255, 255, 255, 0.35);
  backdrop-filter: blur(3px) saturate(1.6);
}
.list {
  height: 84px; overflow: auto; margin-top: 12px; border-radius: 10px; background-color: #0b0f17;
  mask-image: linear-gradient(to bottom, black 65%, transparent);
}
.list div { padding: 4px 10px; font-size: 13px; border-bottom: 1px solid #1c2232; }
#sidebar { width: 300px; flex-shrink: 0; }
#tools { width: 300px; }
.effects { margin-top: 24px; padding: 12px; background: #141c30; }
.fx { width: 230px; height: 80px; effect: orbit; --orbit-color: #72dfef; --orbit-radius: 7px; }
.fxclip { width: 260px; height: 76px; overflow: hidden; border-radius: 14px; margin-top: 10px; filter: blur(0.5px); }
.fxlayer { opacity: 0.65; margin-left: -18px; --orbit-color: #ffcc66; }
#go { effect: lightning; --lightning-reach: 3px; --lightning-glow: 3px; --lightning-arcs: 2; --lightning-strikes: 0; }
#status { margin-top: 10px; font-size: 13px; color: #6be3c7; }
</style>
</head>
<body>
<div class="panel">
  <h1>Ruin in Lumina</h1>
  <div class="sub">HTML and CSS by Ruin, pixels by Lumina's renderer. The triangle is Lumina's, drawn inside the page.</div>
  <canvas id="view"></canvas>
  <div class="row">
    <button id="go">Press me</button>
    <input id="name" value="Type here">
    <div class="spinner"></div>
  </div>
  <div class="row chips">
    <span class="chip a">linear</span>
    <span class="chip b">radial</span>
    <span class="chip c">dashed</span>
    <span class="chip a fade">layer</span>
    <span class="chip d">shadow</span>
    <span class="chip e">filter</span>
    <div class="glass"></div>
  </div>
  <div class="list">
    <div>Scroll this list with the wheel</div>
    <div>Its bottom fades: a mask layer</div>
    <div>Clipped to rounded corners</div>
    <div>Every row is Ruin instances</div>
    <div>Drawn with one Slang pipeline</div>
    <div>Through Lumina's bindless heap</div>
    <div>And device addresses</div>
  </div>
  <div id="status">Not pressed yet</div>
</div>
<div id="sidebar">
  <div id="tools"></div>
  <div class="effects">
    <div>Custom C++ effect</div>
    <div id="host-effect" class="fx"></div>
    <div class="fxclip"><div class="fx fxlayer"></div></div>
    <div>Clipping + filtered opacity layer</div>
    <div>Engine render target as an image</div>
    <img src="engine://preview" style="display:block;width:192px;height:144px;border-radius:14px;opacity:0.85">
    <div style="display:flex">
      <img src="engine://preview" style="width:60px;height:45px">
      <img src="atlas://tile" style="width:60px;height:45px">
      <img src="engine://alternate" style="width:60px;height:45px">
      <img src="engine://preview" style="width:60px;height:45px">
    </div>
  </div>
</div>
</body>
</html>
)HTML";
}
