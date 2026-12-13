import React from "react";

import { Form, TextField, Input, Label, Description, FieldError, Button } from "@heroui/react";
export default function Reference() {
  const response = { email: "Already registered", name: "That name is taken" };
  const [errors, setErrors] = React.useState(response);
  const [report, setReport] = React.useState(
    "Submit while a message is showing and onInvalid runs.",
  );
  return (
    <div className="flex flex-col items-start gap-3">
      <Form
        className="w-80 gap-3"
        validationErrors={errors}
        onSubmit={(e) => {
          e.preventDefault();
          setReport(
            Array.from(new FormData(e.currentTarget), ([k, v]) => k + "=" + String(v)).join(", "),
          );
        }}
      >
        <TextField name="email" defaultValue="ada@example.com">
          <Label>Email</Label>
          <Input />
          <Description>Edit this and only its server message clears.</Description>
          <FieldError />
        </TextField>
        <TextField name="name" defaultValue="Ada">
          <Label>Name</Label>
          <Input />
          <FieldError />
        </TextField>
        <div className="flex gap-2">
          <Button type="submit">Submit</Button>
          <Button type="reset" variant="tertiary">
            Reset
          </Button>
          <Button onPress={() => setErrors({ ...response })}>New response</Button>
        </div>
      </Form>
      <p className="max-w-[720px] text-[14.5px] leading-6">{report}</p>
    </div>
  );
}
