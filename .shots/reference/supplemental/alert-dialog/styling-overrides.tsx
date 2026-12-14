import React from "react";

import { Button, AlertDialog } from "@heroui/react";
export default function Reference() {
  return (
    <AlertDialog>
      <Button variant="secondary">Open and watch the panel</Button>
      <AlertDialog.Backdrop>
        <AlertDialog.Container>
          <AlertDialog.Dialog className="rounded-xl">
            <AlertDialog.CloseTrigger />
            <AlertDialog.Header>
              <AlertDialog.Heading>Styled</AlertDialog.Heading>
            </AlertDialog.Header>
            <AlertDialog.Body>A squared corner radius.</AlertDialog.Body>
          </AlertDialog.Dialog>
        </AlertDialog.Container>
      </AlertDialog.Backdrop>
    </AlertDialog>
  );
}
