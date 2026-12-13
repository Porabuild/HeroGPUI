import React from "react";

import { Label, Slider, Form, Button } from "@heroui/react";
export default function Reference() {
  const [result, setResult] = React.useState("Nothing submitted yet");
  return (
    <div className="flex flex-col items-start gap-3">
      <Form
        className="w-80"
        onSubmit={(e) => {
          e.preventDefault();
          const values = new FormData(e.currentTarget);
          setResult("Submitted: min=" + values.get("min") + ", max=" + values.get("max"));
        }}
      >
        <Slider className="w-80" defaultValue={[20, 70]}>
          <Label>Price range</Label>
          <Slider.Track>
            <Slider.Fill />
            <Slider.Thumb index={0} name="min" />
            <Slider.Thumb index={1} name="max" />
          </Slider.Track>
        </Slider>
        <Button type="submit">Save</Button>
      </Form>
      <p className="max-w-[720px] text-[14.5px] leading-6">{result}</p>
    </div>
  );
}
