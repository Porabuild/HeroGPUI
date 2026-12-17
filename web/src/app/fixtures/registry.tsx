"use client";

import { parseDate } from "@internationalized/date";
import { Button, Calendar, Label, ListBox, ListBoxItem, Modal, Select, Sheet } from "@heroui/react";
import type { ReactNode } from "react";

/**
 * Dev-only matched fixtures for upstream/port parity captures
 * (docs/parity/fixtures.md, plan section 5.1). Every entry mirrors one keyed
 * specimen from the native gallery so a capture of the pinned HeroUI packages
 * and a capture of the port show the same content, in the same stage frame the
 * gallery's `preview_wrapper` uses: the composition centered on the background
 * token, nothing else.
 *
 * The fixtures are deliberately static and uncontrolled wherever the gallery
 * specimen is: no timers, no randomness, no network, no moving dates. An
 * interaction capture drives real input against these components; a resting
 * capture must be reproducible byte-for-byte.
 */

/**
 * One registry entry. `stageWidth`/`stageHeight` override the default stage
 * size when a composition needs more room than 640x360 (the open Modal).
 */
export interface FixtureEntry {
  id: string;
  label: string;
  stageWidth?: number;
  stageHeight?: number;
  element: ReactNode;
}

/**
 * The fixed collection behind `state_items()` (gallery/src/pages/components/
 * mod.rs): the slug is the stable key, the display name the label. Mirrored
 * verbatim so Select captures line up option-for-option.
 */
const STATES = [
  { id: "florida", label: "Florida" },
  { id: "delaware", label: "Delaware" },
  { id: "california", label: "California" },
  { id: "texas", label: "Texas" },
  { id: "new-york", label: "New York" },
  { id: "washington", label: "Washington" },
] as const;

/**
 * Mirrors `btn-usage` (gallery/src/pages/components/buttons.rs): one default
 * (Primary) Button labelled "Click me" in a centered specimen row. Keep the
 * default pill corners, including the top left.
 */
function ButtonUsageFixture() {
  return (
    <div className="flex flex-wrap items-center justify-center gap-3">
      <Button>Click me</Button>
    </div>
  );
}

/**
 * Mirrors `sel-main`, the Select Usage specimen (gallery/src/pages/components/
 * pickers.rs). The uncontrolled Select starts closed and unselected with the
 * six entries from state_items(). The 256px column is the gallery's
 * `field_col`/`DEMO_FIELD_W` frame (v3's own `w-64` demo width).
 */
function SelectUsageFixture() {
  return (
    <div className="flex w-64 flex-col gap-3">
      <Select placeholder="Select one">
        <Label>State</Label>
        <Select.Trigger>
          <Select.Value />
          <Select.Indicator />
        </Select.Trigger>
        <Select.Popover>
          <ListBox>
            {STATES.map((state) => (
              <ListBoxItem key={state.id} id={state.id}>
                {state.label}
              </ListBoxItem>
            ))}
          </ListBox>
        </Select.Popover>
      </Select>
    </div>
  );
}

/**
 * Mirrors the Modal gallery's `md-size-md` specimen (gallery/src/pages/
 * components/overlays.rs, "Sizes" section) in its opened state — the state the
 * port reaches through `HEROGPUI_OPEN_OVERLAYS`. Same title ("Size: Md"), the
 * close trigger, and the same one-line panel body, rendered open on load with
 * no trigger button because the comparison target is the open panel itself.
 *
 * The overlay is viewport-fixed and portals to document.body, so it is not
 * clipped by the stage; docs/parity/fixtures.md documents the matching capture
 * frame. `isDismissable` is spelled out even though it defaults to true —
 * the fixture's contract should be readable without checking the package.
 */
function ModalOpenFixture() {
  return (
    <Modal isOpen>
      <Modal.Backdrop isDismissable>
        <Modal.Container size="md">
          <Modal.Dialog>
            <Modal.Header>
              <Modal.Heading>Size: Md</Modal.Heading>
              <Modal.CloseTrigger />
            </Modal.Header>
            <Modal.Body>Every size shares one panel style.</Modal.Body>
          </Modal.Dialog>
        </Modal.Container>
      </Modal.Backdrop>
    </Modal>
  );
}

/**
 * Mirrors `sheet-basic` (gallery/src/pages/components/sheet.rs) in its opened
 * state — `Sheet.Backdrop`, `Sheet.Content`, `Sheet.Dialog`, drag handle, close
 * trigger, heading, body, and Cancel/Confirm secondary footer actions.
 */
function SheetOpenFixture() {
  return (
    <Sheet isOpen isDismissable>
      <Sheet.Backdrop>
        <Sheet.Content className="mx-auto max-h-[95vh] max-w-[420px]">
          <Sheet.Dialog>
            <Sheet.Handle />
            <Sheet.CloseTrigger aria-label="Dismiss details" />
            <Sheet.Header>
              <Sheet.Heading>Sheet Title</Sheet.Heading>
            </Sheet.Header>
            <Sheet.Body>
              <p className="text-sm text-muted">
                This is a bottom sheet built with smooth drag-to-dismiss animations. Try dragging
                the handle down to close, or use the close button.
              </p>
            </Sheet.Body>
            <Sheet.Footer>
              <Button variant="secondary">Cancel</Button>
              <Button variant="secondary">Confirm</Button>
            </Sheet.Footer>
          </Sheet.Dialog>
        </Sheet.Content>
      </Sheet.Backdrop>
    </Sheet>
  );
}

/**
 * Mirrors `sel-clear` (gallery/src/pages/components/pickers.rs): a single-select
 * initialized to California with `Select.ClearButton` visible inside the 256px column.
 */
function SelectClearableFixture() {
  return (
    <div className="flex w-64 flex-col gap-3">
      <Select defaultValue="california" placeholder="Select one">
        <Label>State</Label>
        <Select.Trigger>
          <Select.Value />
          <Select.ClearButton />
          <Select.Indicator />
        </Select.Trigger>
        <Select.Popover>
          <ListBox>
            {STATES.map((state) => (
              <ListBoxItem key={state.id} id={state.id}>
                {state.label}
              </ListBoxItem>
            ))}
          </ListBox>
        </Select.Popover>
      </Select>
    </div>
  );
}

/**
 * Mirrors `cal-default` (gallery/src/pages/components/date_and_time.rs): a
 * deterministic February 2025 month grid with fixed selection (`2025-02-14`).
 */
function CalendarUsageFixture() {
  return (
    <Calendar aria-label="Appointment date" defaultValue={parseDate("2025-02-14")}>
      <Calendar.Header>
        <Calendar.Heading />
        <Calendar.NavButton slot="previous" />
        <Calendar.NavButton slot="next" />
      </Calendar.Header>
      <Calendar.Grid>
        <Calendar.GridHeader>
          {(day) => <Calendar.HeaderCell>{day}</Calendar.HeaderCell>}
        </Calendar.GridHeader>
        <Calendar.GridBody>{(date) => <Calendar.Cell date={date} />}</Calendar.GridBody>
      </Calendar.Grid>
    </Calendar>
  );
}

/**
 * The fixture registry. Ids and stage overrides are mirrored in `FIXTURES` in
 * page.tsx (a server component cannot read across the client boundary); keep
 * the two lists in step when adding a fixture.
 */
export const fixtures: FixtureEntry[] = [
  { id: "button-usage", label: "Button Usage", element: <ButtonUsageFixture /> },
  { id: "select-usage", label: "Select Usage", element: <SelectUsageFixture /> },
  { id: "select-clearable", label: "Select Clearable", element: <SelectClearableFixture /> },
  { id: "calendar-usage", label: "Calendar Usage", element: <CalendarUsageFixture /> },
  {
    id: "modal-open",
    label: "Modal Sizes — Md, open",
    stageWidth: 720,
    stageHeight: 480,
    element: <ModalOpenFixture />,
  },
  {
    id: "sheet-open",
    label: "Sheet Basic, open",
    stageWidth: 720,
    stageHeight: 480,
    element: <SheetOpenFixture />,
  },
];

/**
 * Renders one registry entry by id. page.tsx validates the id before rendering,
 * so an unknown id renders nothing rather than inventing content.
 */
export function FixtureStage({ id }: { id: string }) {
  const fixture = fixtures.find((entry) => entry.id === id);
  if (!fixture) {
    return null;
  }
  return fixture.element;
}
