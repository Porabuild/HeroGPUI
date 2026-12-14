import React from "react";

import { Disclosure, Button } from "@heroui/react";
export default function Reference() {
  return (
    <Disclosure id="shipping" defaultExpanded>
      <Disclosure.Heading>
        <Button slot="trigger" variant="secondary">
          Shipping details
          <Disclosure.Indicator />
        </Button>
      </Disclosure.Heading>
      <Disclosure.Content>
        <Disclosure.Body>Ships in 2-4 business days.</Disclosure.Body>
      </Disclosure.Content>
    </Disclosure>
  );
}
