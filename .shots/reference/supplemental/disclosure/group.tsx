import React from "react";

import { Disclosure, DisclosureGroup, Button } from "@heroui/react";
export default function Reference() {
  return (
    <DisclosureGroup defaultExpandedKeys={["returns"]}>
      <Disclosure id="returns">
        <Disclosure.Heading>
          <Button slot="trigger" variant="secondary">
            Returns
            <Disclosure.Indicator />
          </Button>
        </Disclosure.Heading>
        <Disclosure.Content>
          <Disclosure.Body>Free returns within 30 days.</Disclosure.Body>
        </Disclosure.Content>
      </Disclosure>
      <Disclosure id="warranty">
        <Disclosure.Heading>
          <Button slot="trigger" variant="secondary">
            Warranty
            <Disclosure.Indicator />
          </Button>
        </Disclosure.Heading>
        <Disclosure.Content>
          <Disclosure.Body>Two years of coverage.</Disclosure.Body>
        </Disclosure.Content>
      </Disclosure>
    </DisclosureGroup>
  );
}
