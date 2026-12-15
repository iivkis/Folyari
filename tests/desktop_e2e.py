"""Independent Windows E2E: drive the real debug-preview WebView using W3C WebDriver.
No automation endpoint, credentials, or new permissions are added to the application.
Only the test runner opens a local WebDriver session. No DOM event injection.
"""
import base64
import ctypes
from ctypes import wintypes
import json
import math
from pathlib import Path
from visual_evidence import Evidence
import subprocess
import sys
import time
import urllib.error
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
EXE = ROOT / "target/x86_64-pc-windows-msvc/debug/folyari-desktop.exe"
EVIDENCE = ROOT / "target/desktop-evidence"
ELEMENT = "element-6066-11e4-a52e-4f735466cecf"
BASE = "http://127.0.0.1:9515"
OPENER = urllib.request.build_opener(urllib.request.ProxyHandler({}))

class DriverError(RuntimeError):
    def __init__(self, value):
        self.code = value.get("error", "unknown error")
        super().__init__(self.code + ": " + value.get("message", ""))

def request(method, path, body=None):
    data = None if body is None else json.dumps(body).encode("utf-8")
    req = urllib.request.Request(BASE + path, data=data, method=method,
                                 headers={"Content-Type": "application/json"})
    try:
        with OPENER.open(req, timeout=30) as response:
            value = json.load(response)["value"]
    except urllib.error.HTTPError as error:
        raise DriverError(json.load(error)["value"]) from error
    if isinstance(value, dict) and "error" in value:
        raise DriverError(value)
    return value

def wait(check, description, seconds=15):
    until = time.monotonic() + seconds
    while time.monotonic() < until:
        try:
            result = check()
            if result:
                return result
        except DriverError as error:
            if error.code not in ("no such element", "stale element reference"):
                raise
        time.sleep(0.1)
    raise AssertionError("Timed out: " + description)

class Session:
    def __init__(self, runtime_dir):
        result = request("POST", "/session", {"capabilities": {"alwaysMatch": {
            "browserName": "webview2",
            "ms:edgeOptions": {"binary": str(EXE), "webviewOptions": {
                "browserExecutableFolder": str(runtime_dir)
            }}
        }}})
        self.path = "/session/" + result["sessionId"]
        print("WebDriver capabilities:", json.dumps(result["capabilities"], ensure_ascii=True))
        self.evidence = Evidence(EVIDENCE, result["capabilities"])

    def call(self, method, path, body=None):
        return request(method, self.path + path, body)

    def js(self, script, *args):
        # Read-only assertions and geometry inspection. Input is through WebDriver.
        return self.call("POST", "/execute/sync", {"script": script, "args": list(args)})

    def element(self, selector):
        return self.call("POST", "/element", {"using": "css selector", "value": selector})[ELEMENT]

    def click(self, selector):
        self.call("POST", "/element/" + self.element(selector) + "/click", {})

    def text(self, selector):
        return self.call("GET", "/element/" + self.element(selector) + "/text")

    def type(self, selector, text):
        self.call("POST", "/element/" + self.element(selector) + "/value", {"text": text})

    def key(self, key):
        self.call("POST", "/actions", {"actions": [{"type": "key", "id": "keyboard",
            "actions": [{"type": "keyDown", "value": key}, {"type": "keyUp", "value": key}]}]})

    def point(self, x, y):
        self.call("POST", "/actions", {"actions": [{"type": "pointer", "id": "mouse",
            "parameters": {"pointerType": "mouse"}, "actions": [
                {"type": "pointerMove", "duration": 100, "origin": "viewport", "x": round(x), "y": round(y)},
                {"type": "pointerDown", "button": 0}, {"type": "pointerUp", "button": 0}
            ]}]})

    def screenshot(self, name):
        state = self.js("""
            const c=document.querySelector('#atlas-canvas'),d=c?.dataset;
            return {viewportWidth:innerWidth,viewportHeight:innerHeight,dpr:devicePixelRatio,
                rasterWidth:c?.width??null,rasterHeight:c?.height??null,
                renderer:d?.renderer??null,scene:d?.scene??(document.querySelector('#login-form')?'Login':'Unknown'),
                lod:d?.lod??null,triangles:d?.triangles?Number(d.triangles):null,
                drawCalls:d?.drawCalls?Number(d.drawCalls):null,textureCount:d?.textureCount?Number(d.textureCount):null,
                adapter:d?.adapter??null,zoom:d?.zoom?Number(d.zoom):null,
                azimuth:d?.azimuth?Number(d.azimuth):null,elevation:d?.elevation?Number(d.elevation):null,
                diagnostics:!!document.querySelector('#engine-diagnostics')};
        """)
        data = base64.b64decode(self.call("GET", "/screenshot"), validate=True)
        self.evidence.add(name, data, state)

    def close(self):
        try:
            self.call("DELETE", "")
        except DriverError as error:
            if error.code not in ("invalid session id", "no such window"):
                raise

def window_process():
    user = ctypes.windll.user32
    kernel = ctypes.windll.kernel32
    user.FindWindowW.argtypes = [wintypes.LPCWSTR, wintypes.LPCWSTR]
    user.FindWindowW.restype = wintypes.HWND
    user.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
    kernel.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel.OpenProcess.restype = wintypes.HANDLE
    kernel.QueryFullProcessImageNameW.argtypes = [wintypes.HANDLE, wintypes.DWORD,
        wintypes.LPWSTR, ctypes.POINTER(wintypes.DWORD)]
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    hwnd = user.FindWindowW(None, "FOLYARI")
    if not hwnd:
        return None
    pid = wintypes.DWORD()
    user.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
    handle = kernel.OpenProcess(0x00101000, False, pid.value)  # SYNCHRONIZE | QUERY_LIMITED_INFORMATION
    if not handle:
        return None
    path = ctypes.create_unicode_buffer(32768)
    length = wintypes.DWORD(len(path))
    if not kernel.QueryFullProcessImageNameW(handle, 0, path, ctypes.byref(length)) or Path(path.value).resolve() != EXE.resolve():
        kernel.CloseHandle(handle)
        raise AssertionError("Unexpected process owns FOLYARI window")
    return hwnd, handle

def resize(hwnd, width, height):
    user = ctypes.windll.user32
    user.ShowWindow.argtypes = [wintypes.HWND, ctypes.c_int]
    user.SetWindowPos.argtypes = [wintypes.HWND, wintypes.HWND, ctypes.c_int, ctypes.c_int,
        ctypes.c_int, ctypes.c_int, wintypes.UINT]
    user.ShowWindow(hwnd, 9)  # SW_RESTORE
    assert user.SetWindowPos(hwnd, None, 0, 0, width, height, 0x16), "Native window resize failed"

def view_geometry(session):
    return session.js("""
        const c = document.getElementById('atlas-canvas');
        if (!c) return null;
        const r = c.getBoundingClientRect();
        return {x:r.x,y:r.y,w:r.width,h:r.height,cw:c.clientWidth,ch:c.clientHeight,
          bw:c.width,bh:c.height,dpr:devicePixelRatio,iw:innerWidth,ih:innerHeight,
          scroll:document.documentElement.scrollWidth,
          inspectorScroll:document.querySelector("#atlas-inspector").scrollWidth,
          inspectorWidth:document.querySelector("#atlas-inspector").clientWidth};
    """)

def check_raster(g):
    assert g["cw"] > 0 and g["ch"] > 0 and g["bw"] > 0 and g["bh"] > 0
    scale = min(g["dpr"], 4096/g["cw"], 4096/g["ch"], math.sqrt(8388608/g["cw"]/g["ch"]))
    assert g["bw"] == max(1, math.floor(g["cw"]*scale))
    assert g["bh"] == max(1, math.floor(g["ch"]*scale))
    assert g["scroll"] <= g["iw"] + 1, "Horizontal overflow"
    assert g["inspectorScroll"] <= g["inspectorWidth"] + 1, "Inspector horizontal overflow"

def lab_state(session):
    return session.js("""
        const d=document.querySelector('#atlas-canvas')?.dataset;
        return d?.renderer==='webgl2'&&d.scene==='Model Lab'&&d.lod?
            {lod:d.lod,zoom:Number(d.zoom),azimuth:Number(d.azimuth),elevation:Number(d.elevation)}:null;
    """)

def lab_zoom(session, direction):
    old = wait(lambda: lab_state(session), "rendered Model Lab state")
    session.click('[aria-label="Zoom '+direction+'"]')
    return wait(lambda: (v := lab_state(session)) and v["zoom"] != old["zoom"] and v,
                "rendered model zoom "+direction)

def capture_lab(session, hwnd):
    wait(lambda: lab_state(session), "rendered Model Lab")
    session.screenshot("05-model-lab")
    # Start at the lowest mesh level, then increase through both thresholds.
    state = lab_state(session)
    for _ in range(16):
        if state["lod"] == "LOW":
            break
        state = lab_zoom(session, "out")
    assert state["lod"] == "LOW", "Could not reach low LOD"
    session.screenshot("06-model-lab-low")
    for level, name in (("MEDIUM","07-model-lab-medium"), ("HIGH","08-model-lab-high")):
        for _ in range(16):
            if state["lod"] == level:
                break
            state = lab_zoom(session, "in")
        assert state["lod"] == level, "Could not reach "+level+" LOD"
        session.screenshot(name)
    old = state["azimuth"]
    session.click('[aria-label="Rotate right"]')
    session.click('[aria-label="Rotate right"]')
    wait(lambda: (v := lab_state(session)) and v["azimuth"] == (old+30)%360 and v["lod"]=="HIGH",
         "rotated high detail model")
    session.screenshot("09-model-lab-rotated")
    session.key("\ue033")
    wait(lambda: session.element("#engine-diagnostics"), "Model Lab F3")
    wait(lambda: session.js("return document.querySelector('#engine-diagnostics').textContent.includes('Model Lab')"), "Model Lab diagnostic state")
    session.screenshot("11-model-lab-diagnostics")
    session.key("\ue033")
    wait(lambda: session.js("return !document.querySelector('#engine-diagnostics')"), "Model Lab F3 closed")
    original = view_geometry(session)
    rect = wintypes.RECT()
    ctypes.windll.user32.GetWindowRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]
    assert ctypes.windll.user32.GetWindowRect(hwnd, ctypes.byref(rect)), "Native window bounds"
    try:
        resize(hwnd, 680, 600)
        wait(lambda: (v := view_geometry(session)) and v["iw"] < original["iw"], "narrow Model Lab")
        time.sleep(.5)
        check_raster(view_geometry(session))
        session.screenshot("10-model-lab-narrow")
    finally:
        resize(hwnd, rect.right-rect.left, rect.bottom-rect.top)
        wait(lambda: (v := view_geometry(session)) and v["iw"] == original["iw"] and v["ih"] == original["ih"], "restore original Model Lab viewport")
    session.click("#model-lab-toggle")
    wait(lambda: session.element("#body-2") and session.js("return document.querySelector('#atlas-canvas').dataset.scene === 'Stellar Atlas'"), "return to atlas")

def run(session):
    hwnd, process = wait(window_process, "native application window")
    kernel = ctypes.windll.kernel32
    kernel.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
    kernel.GetExitCodeProcess.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
    try:
        wait(lambda: session.js("return !document.querySelector('#login-submit')?.disabled && !!document.querySelector('#login-submit')"), "native login ready")
        assert session.js("return document.querySelector('#access-key').type") == "password"
        assert session.js("return [...document.querySelectorAll(\'#login-form button, #login-form input\')].every(e=>getComputedStyle(e).borderRadius===\'0px\')"), "Square login controls"
        session.screenshot("01-login")
        session.click("#operator")
        session.type("#operator", "operator")
        session.key("\ue004")  # Tab
        wait(lambda: session.js("return document.activeElement.id === 'access-key'"), "Tab focuses masked key")
        session.type("#access-key", "wrong")
        session.key("\ue007")  # Enter
        wait(lambda: "Access Denied" in session.text("#login-message"), "invalid login")
        assert session.js("return document.querySelector('#access-key').value") == ""
        session.screenshot("01b-login-denied")
        session.type("#access-key", "demo")
        session.key("\ue007")
        wait(lambda: session.element("#body-2"), "Atlas after successful keyboard login")
        session.click("#pause-toggle")
        wait(lambda: session.text("#pause-toggle") == "Resume", "local pause")
        session.click("#body-2")
        wait(lambda: session.text("#selected-body") == "Hano-Folyari", "object button")
        wait(lambda: session.js("return document.querySelector('#atlas-canvas').dataset.renderer === 'webgl2'"), "drawn canvas")
        g = view_geometry(session)
        check_raster(g)
        session.screenshot("02-atlas")
        session.click("#model-lab-toggle")
        wait(lambda: session.element("#model-lab-status") and session.js("return document.querySelector(\'#atlas-canvas\').dataset.renderer === \'webgl2\'"), "industrial model lab")
        capture_lab(session, hwnd)
        g = view_geometry(session)
        check_raster(g)

        # A true pointer click on a projected planet, calculated independently from
        # displayed world coordinates and the documented default camera.
        xyz = session.js("return [...document.querySelectorAll('#body-properties td')].slice(0,3).map(x=>Number(x.textContent))")
        assert len(xyz) == 3 and all(math.isfinite(x) for x in xyz)
        session.click("#body-0")
        a, e = math.radians(35), math.radians(50)
        x, y, z = xyz
        scale = min(g["cw"], g["ch"]) / 18
        px = g["cw"]/2 + (x*math.cos(a)+y*math.sin(a))*scale
        py = g["ch"]/2 - (-x*math.sin(a)*math.sin(e)+y*math.cos(a)*math.sin(e)+z*math.cos(e))*scale
        session.point(g["x"]+px*g["w"]/g["cw"], g["y"]+py*g["h"]/g["ch"])
        wait(lambda: session.text("#selected-body") == "Hano-Folyari", "actual pointer selection")

        session.key("q")
        wait(lambda: "25°" in session.text(".map-tag"), "keyboard camera rotation")
        session.key("g")
        wait(lambda: session.js("return document.querySelector('#grid-toggle').getAttribute('aria-pressed') === 'true'"), "keyboard grid toggle")
        session.key("\ue033")  # F3
        wait(lambda: session.element("#engine-diagnostics"), "F3")
        wait(lambda: session.js("""
            return [...document.querySelectorAll('#engine-diagnostics td')].some(x=>x.textContent.includes(' ms'))
        """), "measured diagnostics")
        session.screenshot("03-diagnostics")
        session.key("\ue033")
        wait(lambda: session.js("return !document.querySelector('#engine-diagnostics')"), "F3 closes")

        resize(hwnd, 680, 600)
        narrow = wait(lambda: (v := view_geometry(session)) and v["iw"] < g["iw"] and v["bw"] > 0 and v, "native narrower viewport")
        time.sleep(0.5)
        narrow = view_geometry(session)
        check_raster(narrow)
        session.screenshot("04-narrow")
        resize(hwnd, 1200, 760)
        wait(lambda: (v := view_geometry(session)) and v["iw"] > narrow["iw"], "native wider viewport")
        time.sleep(0.5)
        check_raster(view_geometry(session))
        session.key("\ue00c")  # Escape: return to login
        wait(lambda: session.element("#login-form"), "Escape returns to Login")
        assert session.js("return document.querySelector('#operator').value === '' && document.querySelector('#access-key').value === ''")
        session.screenshot("12-login-return")
        try:
            session.key("\ue00c")  # Escape: exit the actual native process
        except DriverError as error:
            if error.code not in ("invalid session id", "no such window", "unknown error"):
                raise
        assert kernel.WaitForSingleObject(process, 15000) == 0, "Application did not close"
        code = wintypes.DWORD()
        assert kernel.GetExitCodeProcess(process, ctypes.byref(code)) and code.value == 0, "Application did not exit normally"
        session.evidence.finish()
        print("External WebDriver: keyboard, mouse, native resize, diagnostics, session reset, visual evidence and normal exit passed.")
    finally:
        kernel.CloseHandle(process)

def main():
    EVIDENCE.mkdir(parents=True, exist_ok=True)
    driver, runtime_dir = map(Path, sys.argv[1:3])
    session = None
    with (EVIDENCE / "webdriver.log").open("w", encoding="utf-8") as log:
        proc = subprocess.Popen([str(driver), "--port=9515"], stdout=log, stderr=subprocess.STDOUT)
        try:
            def ready():
                try:
                    return request("GET", "/status").get("ready")
                except (OSError, urllib.error.URLError):
                    return False
            wait(ready, "local Edge WebDriver startup")
            session = Session(runtime_dir)
            run(session)
        except Exception:
            if session:
                try:
                    session.screenshot("failure")
                except Exception:
                    pass  # Preserve original error.
            raise
        finally:
            try:
                if session:
                    session.close()
            finally:
                proc.terminate()
                try:
                    proc.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait(timeout=10)

if __name__ == "__main__":
    main()
