import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { runInNewContext } from "node:vm";

// Run each real bootstrap's event registration without starting WASM. The
// canvas listener represents GPUI's wheel input boundary: a field steps once
// per event, while a scroller consumes the event's distance and hit-test point.
function wheelHarness(htmlPath) {
  const html = readFileSync(new URL(htmlPath, import.meta.url), "utf8");
  const modules = [...html.matchAll(/<script type="module">([\s\S]*?)<\/script>/g)];
  assert.equal(modules.length, 1);
  const source = modules[0][1];
  assert.match(source, /\n\s*boot\(\);\s*$/);
  const delivered = [];
  const captures = [];
  const frames = new Map();
  let frameId = 0;

  class WheelEvent {
    static DOM_DELTA_PIXEL = 0;
    static DOM_DELTA_LINE = 1;

    constructor(type, options) {
      Object.assign(this, { type, isTrusted: false, ...options });
    }

    preventDefault() {
      this.defaultPrevented = true;
    }

    stopImmediatePropagation() {
      this.propagationStopped = true;
    }
  }

  const canvas = {
    dispatchEvent(event) {
      event.target = canvas;
      for (const capture of captures) {
        capture(event);
        if (event.propagationStopped) return;
      }
      delivered.push(event);
    },
  };

  runInNewContext(source.replace(/\n\s*boot\(\);\s*$/, ""), {
    WheelEvent,
    document: {
      querySelector: (selector) => (selector === "canvas" ? canvas : null),
      addEventListener(type, callback) {
        if (type === "wheel") captures.push(callback);
      },
    },
    window: { addEventListener() {} },
    requestAnimationFrame(callback) {
      frames.set(++frameId, callback);
      return frameId;
    },
    cancelAnimationFrame: (id) => frames.delete(id),
  });

  return (options) => {
    const event = new WheelEvent("wheel", { isTrusted: true, ...options });
    canvas.dispatchEvent(event);
    let frame = 0;
    while (frames.size) {
      assert.ok(++frame < 100, "wheel animation must settle");
      const [id, callback] = frames.entries().next().value;
      frames.delete(id);
      callback(frame * 16);
    }
    assert.equal(delivered.length, 1, "one wheel action must remain one field step");
    assert.equal(delivered[0], event, "GPUI must receive the original trusted wheel event");
    for (const [key, value] of Object.entries(options)) {
      assert.equal(delivered[0][key], value, `${key} must reach GPUI unchanged`);
    }
  };
}

for (const html of ["../public/gallery/index.html", "../../crates/herogpui-web/index.html"]) {
  test(`${html} clears mouse hover on canvas exit without moving drags or touches`, () => {
    const source = readFileSync(new URL(html, import.meta.url), "utf8");
    const module = source.match(/<script type="module">([\s\S]*?)<\/script>/)?.[1];
    const moves = [];
    const canvas = { dispatchEvent: (event) => moves.push(event) };
    const leave = runInNewContext(module.replace(/boot\(\);\s*$/, "clearCanvasHover"), {
      window: { addEventListener() {} },
      document: { querySelector: (selector) => (selector === "body > canvas" ? canvas : null) },
      PointerEvent: class {
        constructor(type, init) {
          Object.assign(this, { type, ...init });
        }
      },
    });
    const event = {
      target: canvas,
      pointerType: "mouse",
      pointerId: 3,
      shiftKey: true,
      buttons: 0,
    };
    leave({ ...event, target: {} });
    leave({ ...event, buttons: 1 });
    leave({ ...event, pointerType: "touch" });
    leave({ ...event, pointerType: "pen" });
    assert.equal(moves.length, 0);
    leave(event);
    assert.equal(moves.length, 1);
    const [move] = moves;
    assert.equal(move.type, "pointermove");
    assert.equal(move.pointerId, 3);
    assert.equal(move.shiftKey, true);
    assert.ok(move.clientX < 0 && move.clientY < 0);
  });

  test(`${html} preserves wheel count, coordinates, axes, units and modifiers`, () => {
    for (const input of [
      { deltaX: 0, deltaY: 120, deltaMode: 0 },
      { deltaX: 0, deltaY: -3, deltaMode: 1 },
      { deltaX: 73, deltaY: -120, deltaMode: 0 },
      { deltaX: 2, deltaY: -3, deltaMode: 0 },
      { deltaX: 0, deltaY: 120, deltaMode: 0, shiftKey: true },
      { deltaX: 0, deltaY: 120, deltaMode: 0, ctrlKey: true, altKey: true, metaKey: true },
    ]) {
      wheelHarness(html)({
        clientX: 740,
        clientY: 510,
        screenX: 880,
        screenY: 620,
        shiftKey: false,
        ctrlKey: false,
        altKey: false,
        metaKey: false,
        ...input,
      });
    }
  });

  test(`${html} carries the artifact version to the glue and WASM URLs`, () => {
    const source = readFileSync(new URL(html, import.meta.url), "utf8");
    const assetFunction = source.match(/function assetUrl\(name\) \{[\s\S]*?\n      \}/)?.[0];
    assert.ok(assetFunction, "the bootstrap must expose its asset URL helper");

    const assetUrl = (href, name) =>
      runInNewContext(`${assetFunction}\nassetUrl(name);`, {
        URL,
        URLSearchParams,
        name,
        window: { location: { href, search: new URL(href).search } },
      });

    assert.equal(
      assetUrl("http://127.0.0.1:8765/gallery/index.html?v=33d123", "herogpui_web.js"),
      "http://127.0.0.1:8765/gallery/herogpui_web.js?v=33d123",
    );
    assert.equal(
      assetUrl("http://127.0.0.1:8765/gallery/index.html?v=33d123", "herogpui_web_bg.wasm"),
      "http://127.0.0.1:8765/gallery/herogpui_web_bg.wasm?v=33d123",
    );
    assert.equal(
      assetUrl("http://127.0.0.1:8765/gallery/index.html", "herogpui_web.js"),
      "http://127.0.0.1:8765/gallery/herogpui_web.js",
    );
    assert.match(source, /await init\(\{ module_or_path: wasmUrl \}\)/);
  });
}

for (const html of ["../public/gallery/index.html", "../../crates/herogpui-web/index.html"]) {
  test(`${html} waits for the GPUI window before hiding the loader`, async () => {
    const bootstrap = readFileSync(new URL(html, import.meta.url), "utf8");
    const script = bootstrap.match(/<script type="module">([\s\S]*?)<\/script>/)?.[1];
    assert.ok(script);
    const events = [];
    const window = {
      location: new URL("http://localhost/gallery/index.html"),
      addEventListener() {},
    };
    window.parent = window;
    const bindings = {
      default: async () => {},
      run: () => events.push("launch"),
      is_ready: () => events.includes("window"),
    };
    await runInNewContext(script.replace("import(assetUrl('herogpui_web.js'))", "bindings"), {
      window,
      bindings,
      URL,
      URLSearchParams,
      performance,
      fetch: async () => ({ ok: false }),
      document: {
        documentElement: { classList: { toggle() {} } },
        getElementById: () => ({ remove: () => events.push("remove") }),
      },
      setTimeout(resolve) {
        events.push("window");
        resolve();
      },
    });
    assert.deepEqual(events, ["launch", "window", "remove"]);
  });
}

for (const html of ["../public/gallery/index.html", "../../crates/herogpui-web/index.html"]) {
  test(`${html} restores control order after a panel paints before its trigger`, () => {
    const source = readFileSync(new URL(html, import.meta.url), "utf8");
    const script = source.match(/<script type="module">([\s\S]*?)<\/script>/)?.[1];
    assert.ok(script);
    class Element {
      children = [];
      style = {};
      attrs = new Map();
      get firstElementChild() {
        return this.children[0] ?? null;
      }
      get nextElementSibling() {
        const siblings = this.parentNode.children;
        return siblings[siblings.indexOf(this) + 1] ?? null;
      }
      addEventListener() {}
      setAttribute(k, v) {
        this.attrs.set(k, v);
      }
      getAttribute(k) {
        return this.attrs.get(k);
      }
      removeAttribute(k) {
        this.attrs.delete(k);
      }
      contains() {
        return false;
      }
      append(el) {
        this.insertBefore(el, null);
      }
      remove() {
        if (!this.parentNode) return;
        const siblings = this.parentNode.children;
        siblings.splice(siblings.indexOf(this), 1);
        this.parentNode = null;
      }
      insertBefore(el, before) {
        el.remove();
        el.parentNode = this;
        this.children.splice(before ? this.children.indexOf(before) : this.children.length, 0, el);
      }
    }
    const document = {
      body: new Element(),
      createElement: () => new Element(),
      querySelector: () => null,
    };
    const connect = runInNewContext(script.replace(/boot\(\);\s*$/, "connectControls;"), {
      document,
      window: { addEventListener() {} },
      queueMicrotask: (fn) => fn(),
    });
    let update;
    connect(
      (fn) => {
        update = (rows) => fn(JSON.stringify(rows));
      },
      () => assert.fail("unexpected action"),
    );
    const root = document.body.firstElementChild;
    const trigger = { id: "trigger", role: "Button", parents: [], bounds: [0, 0, 100, 36] };
    const panel = { id: "panel", role: "Group", parents: [], bounds: [0, 36, 300, 120] };
    const action = { ...trigger, id: "action", parents: ["panel"] };
    update([panel]);
    const original = root.firstElementChild;
    update([trigger, panel, action]);
    assert.deepEqual(
      root.children.map((el) => el.id),
      ["trigger", "panel"],
    );
    assert.equal(root.children[1], original);
    assert.equal(original.firstElementChild.id, "action");
    update([panel, action, trigger]);
    assert.equal(root.firstElementChild, original);
    assert.deepEqual(
      root.children.map((el) => el.id),
      ["panel", "trigger"],
    );
    // The proxy for an edited field is hidden while GPUI's IME is active.
    // A trailing button must remain a visible sibling inside the same group.
    const field = { ...trigger, id: "query", role: "SearchInput", parents: ["panel"] };
    const clear = { ...trigger, id: "clear", parents: ["query", "panel"] };
    update([panel, field, clear]);
    assert.deepEqual(
      original.children.map((el) => el.id),
      ["query", "clear"],
    );
    update([panel, field]);
    assert.equal(original.children.length, 1);
    // The plain tab panel is a GPUI stop. It must accept programmatic
    // focus without becoming a second browser-managed sequential stop.
    const tabPanel = { ...panel, id: "content", role: "TabPanel" };
    update([tabPanel]);
    assert.equal(root.firstElementChild.getAttribute("role"), "tabpanel");
    assert.equal(root.firstElementChild.tabIndex, -1);
    // A segmented date or time field owns a GPUI focus handle. A plain
    // labelled group must not gain a stop from sharing the same role.
    update([{ ...panel, id: "date-start", focusable: true }, panel]);
    assert.equal(root.firstElementChild.getAttribute("role"), "group");
    assert.notEqual(root.children[1].tabIndex, -1);
    assert.equal(root.firstElementChild.tabIndex, -1);
    // The calendar keeps its identity while disabled or in year mode.
    const grid = { ...panel, role: "Application" };
    update([grid]);
    assert.notEqual(root.firstElementChild.tabIndex, -1);
    update([{ ...grid, focusable: true }]);
    assert.equal(root.firstElementChild.tabIndex, -1);
    update([grid]);
    assert.notEqual(root.firstElementChild.tabIndex, -1);
  });
}
