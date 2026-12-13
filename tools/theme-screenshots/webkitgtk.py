# SPDX-License-Identifier: Apache-2.0
# Copyright (c) 2026 Ahmed Faisal Alnasser

"""Captures the theme scenes in the system WebKitGTK 4.1, the engine the Linux desktop app runs in (G2 THEME1).

Run by tools/theme-screenshots/capture.mjs under a virtual display:
    xvfb-run -a /usr/bin/python3.12 -I tools/theme-screenshots/webkitgtk.py job.json out_dir
The job holds the app URL and the scenes (id, viewport, script). Each scene gets a fresh ephemeral web context (empty
storage, like a new Playwright context), runs its script with call_async_javascript_function (which awaits it), and is
saved from the offscreen window as PNG, with the element boxes the script returns in <id>.json. Needs the GObject
bindings for WebKit2 4.1 (python3-gi, gir1.2-webkit2-4.1) and xvfb; nothing is installed by this script.
"""

import json
import os
import sys

import gi

gi.require_version("Gtk", "3.0")
gi.require_version("WebKit2", "4.1")
from gi.repository import GLib, Gtk, WebKit2  # noqa: E402

SCENE_TIMEOUT_S = 120


def main():
    job = json.load(open(sys.argv[1], encoding="utf-8"))
    out_dir = sys.argv[2]
    os.makedirs(out_dir, exist_ok=True)
    scenes = list(job["scenes"])
    failures = []
    state = {"win": None, "timer": None}

    def finish_scene(scene, error=None):
        if state["timer"]:
            GLib.source_remove(state["timer"])
            state["timer"] = None
        if error:
            failures.append({"id": scene["id"], "error": error})
            print(f"FAIL {scene['id']}: {error}", flush=True)
        if state["win"]:
            state["win"].destroy()
            state["win"] = None
        GLib.idle_add(next_scene)

    def next_scene():
        if not scenes:
            Gtk.main_quit()
            return False
        scene = scenes.pop(0)
        width, height = scene["viewport"]["width"], scene["viewport"]["height"]
        context = WebKit2.WebContext.new_ephemeral()
        view = WebKit2.WebView.new_with_context(context)
        if scene.get("init"):
            # Runs before the app's own scripts, like Playwright's addInitScript.
            view.get_user_content_manager().add_script(WebKit2.UserScript.new(
                scene["init"], WebKit2.UserContentInjectedFrames.TOP_FRAME,
                WebKit2.UserScriptInjectionTime.START, None, None))
        view.get_settings().set_hardware_acceleration_policy(WebKit2.HardwareAccelerationPolicy.NEVER)
        view.set_size_request(width, height)
        win = Gtk.OffscreenWindow()
        win.set_default_size(width, height)
        win.add(view)
        win.show_all()
        state["win"] = win
        loaded = {"done": False}

        def grab():
            pixbuf = win.get_pixbuf()
            pixbuf.savev(os.path.join(out_dir, f"{scene['id']}.png"), "png", [], [])
            print(f"ok   {scene['id']} {pixbuf.get_width()}x{pixbuf.get_height()}", flush=True)
            finish_scene(scene)
            return False

        def after_script(v, result):
            try:
                value = v.call_async_javascript_function_finish(result)
                with open(os.path.join(out_dir, f"{scene['id']}.json"), "w", encoding="utf-8") as f:
                    f.write(value.to_string())
            except GLib.Error as error:
                finish_scene(scene, error.message)
                return
            GLib.timeout_add(300, grab)

        def on_load(v, event):
            if event == WebKit2.LoadEvent.FINISHED and not loaded["done"]:
                loaded["done"] = True
                v.call_async_javascript_function(scene["script"], -1, None, None, None, None, after_script)

        def on_timeout():
            state["timer"] = None
            finish_scene(scene, "timed out")
            return False

        view.connect("load-changed", on_load)
        state["timer"] = GLib.timeout_add_seconds(SCENE_TIMEOUT_S, on_timeout)
        view.load_uri(job["url"])
        return False

    print(f"WebKitGTK {WebKit2.get_major_version()}.{WebKit2.get_minor_version()}.{WebKit2.get_micro_version()}",
          flush=True)
    GLib.idle_add(next_scene)
    Gtk.main()
    with open(os.path.join(out_dir, "failures.json"), "w", encoding="utf-8") as f:
        json.dump(failures, f, indent=2)
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
