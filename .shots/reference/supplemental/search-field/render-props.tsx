import React from "react";

import { SearchField, Label } from "@heroui/react";
export default function Reference() {
  const [value, setValue] = React.useState("hero");
  const [focus, setFocus] = React.useState(false);
  return (
    <SearchField className="w-64" value={value} onChange={setValue} onFocusChange={setFocus}>
      <Label>
        {value ? "has value" : "empty"} · {focus ? "focused" : "unfocused"} · {value}
      </Label>
      <SearchField.Group>
        <SearchField.SearchIcon />
        <SearchField.Input className="w-full" placeholder="Search" />
        <SearchField.ClearButton />
      </SearchField.Group>
    </SearchField>
  );
}
