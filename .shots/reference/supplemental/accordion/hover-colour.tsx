import React from "react";

import { Accordion } from "@heroui/react";
export default function Reference() {
  return (
    <Accordion>
      <Accordion.Item id="1">
        <Accordion.Heading>
          <Accordion.Trigger className="hover:bg-accent-soft">
            What is HeroGPUI?
            <Accordion.Indicator />
          </Accordion.Trigger>
        </Accordion.Heading>
        <Accordion.Panel>
          <Accordion.Body>A native Rust component library for GPUI.</Accordion.Body>
        </Accordion.Panel>
      </Accordion.Item>
      <Accordion.Item id="2">
        <Accordion.Heading>
          <Accordion.Trigger className="hover:bg-accent-soft">
            Does it support dark mode?
            <Accordion.Indicator />
          </Accordion.Trigger>
        </Accordion.Heading>
        <Accordion.Panel>
          <Accordion.Body>Yes — every token has a light and dark value.</Accordion.Body>
        </Accordion.Panel>
      </Accordion.Item>
      <Accordion.Item id="3">
        <Accordion.Heading>
          <Accordion.Trigger className="hover:bg-accent-soft">
            <div className="flex flex-col">
              Is it production ready?<span className="text-xs text-muted">Short answer</span>
            </div>
            <Accordion.Indicator />
          </Accordion.Trigger>
        </Accordion.Heading>
        <Accordion.Panel>
          <Accordion.Body>The component set is complete; the API is settling.</Accordion.Body>
        </Accordion.Panel>
      </Accordion.Item>
    </Accordion>
  );
}
