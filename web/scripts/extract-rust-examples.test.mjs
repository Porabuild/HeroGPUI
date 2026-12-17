import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import test from "node:test";

import {
  addImports,
  documentationParity,
  humanizeGalleryIds,
  normalizeCollapsedItem,
  namedCalls,
  parseInvocation,
  privateReference,
  removeSpecimenHelpers,
  replaceLayoutHelpers,
  separateExampleDescription,
} from "./extract-rust-examples.mjs";
import {
  helperItems,
  neededBindings,
  pageBindings,
  referencedNames,
} from "./lib/snippet-context.mjs";
import {
  MANIFEST_VERSION,
  buildManifest,
  inputsHash,
  parseExampleSource,
} from "./extract-wasm-sections.mjs";
import { readGalleryComponentSource } from "./lib/gallery-source.mjs";

test("render helpers keep their derives when extracted into Rust snippets", () => {
  const items = helperItems(
    [
      "#[derive(gpui::IntoElement)]",
      "pub(crate) struct Grid(Vec<AnyElement>);",
      "struct Cell(usize);",
      "impl RenderOnce for Grid {}",
    ].join("\n"),
  );
  assert.equal(
    items.get("Grid"),
    [
      "#[derive(gpui::IntoElement)]",
      "struct Grid(Vec<AnyElement>);",
      "impl RenderOnce for Grid {}",
    ].join("\n"),
  );
  assert.equal(items.get("Cell"), "struct Cell(usize);");
});

test("render helpers include inherent methods used by their trait implementation", () => {
  const blocks = [
    "struct AlertRow { width: usize }",
    "impl AlertRow { fn stacked(&self) -> bool { self.width < 640 } }",
    "impl RenderOnce for AlertRow { fn render(self) -> bool { self.stacked() } }",
  ];
  const items = helperItems([...blocks, "impl Unrelated { fn unused() {} }"].join("\n"));
  assert.equal(items.get("AlertRow"), blocks.join("\n"));
});

test("dark-mode presets import ActiveTheme without another theme lookup", () => {
  const code = "let dark = cx.is_dark_theme();";
  assert.match(addImports("", code, []), /use herogpui::prelude::ActiveTheme;/);
  assert.doesNotMatch(addImports("use herogpui::prelude::*;", code, []), /ActiveTheme/);
});

test("labels bound to field focus handles import the GPUI Focusable trait", () => {
  const imports = addImports(
    "use herogpui::prelude::Label;",
    'Label::new("Notes").label_for("notes", state.read(cx).focus_handle(cx))',
    [],
  );
  assert.match(imports, /use herogpui::gpui::Focusable;/);
  assert.doesNotMatch(addImports("", "state.clear_focus_handle()", []), /Focusable/);
});

test("corner styling in sx brings the GPUI Styled trait into generated snippets", () => {
  for (const corner of ["tl", "tr", "bl", "br"]) {
    const imports = addImports(
      "use herogpui::prelude::Button;",
      'Button::new("example").radius(px(8.)).sx(|el| el.rounded_' + corner + "(px(0.)))",
      [],
    );
    assert.ok(imports.includes("use herogpui::gpui::prelude::*;"), corner);
  }
  assert.ok(
    !addImports(
      "use herogpui::prelude::Button;",
      'Button::new("example").radius(px(8.))',
      [],
    ).includes("use herogpui::gpui::prelude::*;"),
    "an inherent radius builder alone does not require Styled",
  );
});

test("documentationParity keeps component examples and reference metadata in sync", () => {
  assert.deepEqual(documentationParity(["button", "date-field"], ["button", "date-field"]), {
    missingReference: [],
    missingExamples: [],
  });
  assert.deepEqual(documentationParity(["button", "new-page"], ["button", "old-page"]), {
    missingReference: ["new-page"],
    missingExamples: ["old-page"],
  });
});

test("wasm section manifest matches generated component examples", () => {
  const examples = JSON.parse(
    readFileSync(resolve(import.meta.dirname, "../src/data/rust-examples.json"), "utf8"),
  );
  const wasmSections = JSON.parse(
    readFileSync(resolve(import.meta.dirname, "../src/data/wasm-sections.json"), "utf8"),
  );

  assert.deepEqual(Object.keys(wasmSections).sort(), Object.keys(examples).sort());

  const missing = [];
  for (const [slug, headings] of Object.entries(wasmSections)) {
    const documented = new Set(examples[slug]?.map((example) => example.heading) ?? []);
    const live = new Set(headings);
    assert.ok(documented.size > 0, `${slug} has wasm examples but no component documentation`);
    for (const heading of headings) {
      assert.ok(documented.has(heading), `${slug}/${heading} is not generated documentation`);
    }
    for (const heading of documented) {
      if (!live.has(heading)) missing.push(`${slug}/${heading}`);
    }
  }

  // The gallery has one source, so every documented example is compiled into
  // the artifact. A new entry here means the manifest was not regenerated
  // after the gallery changed, and a page would ship documentation the
  // browser cannot render.
  assert.deepEqual(missing.sort(), []);
});

test("wasm parity manifest pins the native source and the artifact key", () => {
  const parity = JSON.parse(
    readFileSync(resolve(import.meta.dirname, "../src/data/wasm-parity.json"), "utf8"),
  );
  const nativeSource = readGalleryComponentSource(resolve(import.meta.dirname, "../.."));
  const native = parseExampleSource(nativeSource);

  // The artifact is not committed (CI publishes it keyed by inputsSha256), so
  // the manifest carries no artifact bytes to compare -- only the key.
  assert.equal(parity.version, MANIFEST_VERSION);
  assert.equal(parity.artifactSha256, undefined);
  assert.equal(parity.inputsSha256, inputsHash(resolve(import.meta.dirname, "../..")));
  assert.deepEqual(Object.keys(parity.examples).sort(), [...native.examples.keys()].sort());
  for (const [key, example] of native.examples) {
    assert.equal(parity.examples[key]?.codeSha256, example.codeSha256, `${key} code changed`);
    assert.equal(
      parity.examples[key]?.descriptionSha256,
      example.descriptionSha256,
      `${key} description changed`,
    );
  }
});

test("the manifest rejects unparseable pages and duplicate selector headings", () => {
  assert.throws(
    () => parseExampleSource('component_doc_page!("Broken"'),
    /could not parse component page.*unbalanced macro arguments/,
  );
  const duplicate = `component_doc_page!(
    "Button",
    "Press an action.",
    "use herogpui::Button;",
    vec![("Usage", Button::new("one")), ("Usage", Button::new("two"))],
    cx,
  )`;
  assert.throws(() => parseExampleSource(duplicate), /button has duplicate example heading Usage/);
});

test("the manifest hashes example code past formatting but not past edits", () => {
  const source = `component_doc_page!(
    "Button",
    "Press an action.",
    "use herogpui::Button;",
    vec![("Usage", "Current description.", Button::new("one"))],
    cx,
  )`;
  const baseline = buildManifest(source).parity;
  assert.deepEqual(baseline.sections ?? undefined, undefined);
  assert.equal(baseline.version, MANIFEST_VERSION);

  // Reformatting the gallery must not read as an example change in the
  // manifest diff.
  const formattingOnly = source.replace('Button::new("one")', ' Button::new(  "one", ) ');
  assert.equal(
    buildManifest(formattingOnly).parity.examples["button/Usage"].codeSha256,
    baseline.examples["button/Usage"].codeSha256,
  );

  // A real edit inside a string literal must, because the browser would
  // render the old text next to the new code block.
  const changedString = source.replace('Button::new("one")', 'Button::new("o ne")');
  assert.notEqual(
    buildManifest(changedString).parity.examples["button/Usage"].codeSha256,
    baseline.examples["button/Usage"].codeSha256,
  );

  const changedDescription = source.replace("Current description.", "New description.");
  assert.notEqual(
    buildManifest(changedDescription).parity.examples["button/Usage"].descriptionSha256,
    baseline.examples["button/Usage"].descriptionSha256,
  );

  // The key is whatever inputs hash the caller passes; nothing about the
  // (uncommitted) artifact bytes is recorded.
  assert.equal(buildManifest(source, "abc").parity.inputsSha256, "abc");
  assert.equal(baseline.artifactSha256, undefined);
});

test("raw SVG byte strings keep quotes, URLs and commas inside one example", () => {
  const svg = 'br##"<svg xmlns="http://www.w3.org/2000/svg" d="M0,0">row(a)</svg>"##';
  const code = `gpui::svg().data(${svg})`;
  const source = `component_doc_page!("Icon", "Draw.", "use gpui;", vec![
    ("Usage", ${code}),
    ("Next", gpui::div()),
  ], cx)`;
  const page = parseInvocation(source, 0);
  assert.deepEqual(
    page.sections.map((s) => s.code),
    [code, "gpui::div()"],
  );
  assert.equal(namedCalls(code, new Set(["row"])).length, 0);
  assert.ok(referencedNames("brush + bristle").has("brush"));
});

test("parseInvocation reads explicit section descriptions", () => {
  const source = `component_doc_page!(
    "Date Field",
    "Edit a date.",
    "use herogpui::DateField;",
    vec![
      ("Usage", "Uses the system format.", DateField::new(value)),
      ("Disabled", DateField::new(value).is_disabled(true)),
    ],
    cx,
  )`;

  assert.deepEqual(parseInvocation(source, 0).sections, [
    {
      heading: "Usage",
      description: "Uses the system format.",
      code: "DateField::new(value)",
      baseIndent: 6,
    },
    {
      heading: "Disabled",
      description: undefined,
      code: "DateField::new(value).is_disabled(true)",
      baseIndent: 6,
    },
  ]);
});

test("humanizeGalleryIds preserves multiline constructor indentation", () => {
  const source = `gpui::div()
    .child(Dropdown::new(
        "dd-trigger-dd",
        Button::new("dd-trigger").label("Actions"),
        items,
    ))`;

  assert.equal(
    humanizeGalleryIds(source, "dropdown").code,
    `gpui::div()
    .child(Dropdown::new(
        "dropdown-trigger-dd",
        Button::new("dropdown-trigger").label("Actions"),
        items,
    ))`,
  );
});

test("humanizeGalleryIds preserves collection keys and their selected values", () => {
  for (const item of [
    "AccordionItem",
    "CheckboxOption",
    "CommandItem",
    "ListBoxItem",
    "MenuBarMenu",
    "MenuItem",
    "PickerItem",
    "SidebarGroup",
    "SidebarItem",
    "TabItem",
    "Tag",
    "TreeItem",
  ]) {
    const source = `${item}::new("new-file", "New file");
h::${item}::new("edit-file", "Edit file");
${item}::new(
    "delete-file", "Delete file"
);
list.selected_keys(["new-file", "edit-file"]);`;
    assert.deepEqual(humanizeGalleryIds(source, "list-box"), {
      code: source,
      changed: false,
    });
  }
});

test("tree item keys keep matching expanded keys while the tree id is rewritten", () => {
  const source = `TreeView::new("lb-tree-large", (0..50).map(|group| {
    TreeItem::new(format!("group-{group}"), format!("Folder {group}"))
}).collect()).default_expanded_keys((0..50).map(|group| format!("group-{group}").into()))`;
  assert.equal(
    humanizeGalleryIds(source, "list-box").code,
    source.replace("lb-tree-large", "list-box-tree-large"),
  );
});

test("separateExampleDescription lifts direct static gallery copy", () => {
  const source = `col(vec![
    Button::new("save").label("Save").into_any_element(),
    para(
        "The value is stored by the caller and \\
         submitted with the form.",
        cx,
    ),
])`;

  assert.deepEqual(separateExampleDescription(source), {
    description: "The value is stored by the caller and submitted with the form.",
    code: `col(vec![
    Button::new("save").label("Save").into_any_element(),
])`,
  });
});

test("separateExampleDescription preserves component content and dynamic output", () => {
  const nested = `Card::new().child(para("Card body", cx))`;
  assert.deepEqual(separateExampleDescription(nested), {
    description: undefined,
    code: nested,
  });

  const dynamic = `col(vec![para(&format!("Value: {value}"), cx)])`;
  assert.deepEqual(separateExampleDescription(dynamic), {
    description: undefined,
    code: dynamic,
  });
});

test("normalizeCollapsedItem keeps standard method-chain indentation", () => {
  assert.equal(
    normalizeCollapsedItem(`DatePicker::new(calendar)
        .label("Date")
        .is_disabled(true)`),
    `DatePicker::new(calendar)
    .label("Date")
    .is_disabled(true)`,
  );
});

test("identifiers starting with r are seen by the scanner", () => {
  // `stepOver` used to swallow every `r` while probing for a raw string, so
  // `row(` was never a call and the layout helper leaked into the site.
  assert.equal(namedCalls("row(vec![a])", new Set(["row"])).length, 1);
  assert.ok(referencedNames('radius + r#"raw"#').has("radius"));
});

test("layout helpers expand to public GPUI, keep their type, and drop collectors", () => {
  const { code } = replaceLayoutHelpers("row(Size::ALL.iter().map(|s| Button::new(s)).els())");
  assert.ok(code.startsWith("gpui::div()"));
  assert.ok(code.includes(".children(Size::ALL.iter().map(|s| Button::new(s)))"));
  assert.ok(code.trimEnd().endsWith(".into_any_element()"));
  // A method of the same name is not the helper.
  assert.equal(replaceLayoutHelpers("table.row(x)").changed, false);
});

test("page bindings a snippet reads are lifted, transitively and in order", () => {
  const src = `impl Gallery {
    pub fn page_x(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        fn helper() -> usize { 1 }
        let base = helper();
        let clicks = base + self.count;
        let unused = 3;
        component_doc_page!("X", "", "", vec![("A", Button::new("a").label(format!("{clicks}")))], cx)
    }
}`;
  const bindings = pageBindings(src, src.indexOf("component_doc_page!"));
  const lifted = neededBindings('Button::new("a").label(format!("{clicks}"))', bindings);
  assert.deepEqual(
    lifted.map((binding) => binding.names),
    [["helper"], ["base"], ["clicks"]],
  );
});

test("unfiltered comparison examples keep both choices and remove specimen selectors", () => {
  const source = `let inside = crate::control::specimen_wanted("inside", cx);
let outside = crate::control::specimen_wanted("outside", cx);
crate::control::specimen_wanted(key, cx).then(|| item)`;
  assert.equal(
    removeSpecimenHelpers(source),
    "let inside = true;\nlet outside = true;\nSome(item)",
  );
});

test("shown code may not name gallery-only items", () => {
  assert.equal(
    privateReference({ code: "crate::control::specimen_wanted(k, cx)" }),
    "crate::control::specimen_wanted",
  );
  assert.equal(privateReference({ code: "herogpui_core::oklch(1., 0., 0.)" }), "herogpui_core");
  assert.equal(privateReference({ code: "fn f(cx: &mut Context<'_, Gallery>) {}" }), "Gallery");
  assert.equal(
    privateReference({ code: "fn f(cx: &mut Context<'_, Gallery>) {}", context: "view" }),
    null,
  );
  assert.equal(privateReference({ code: "herogpui::core::oklch(1., 0., 0.)" }), null);
});
