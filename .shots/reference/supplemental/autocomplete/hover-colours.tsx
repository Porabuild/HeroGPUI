import React from "react";

import { Autocomplete, Label, ListBox, SearchField, useFilter } from "@heroui/react";
export default function Reference() {
  const { contains } = useFilter({ sensitivity: "base" });
  const items = ["Rust", "TypeScript", "Python", "Go", "Swift", "Kotlin"].map((name) => ({
    id: name.toLowerCase(),
    name,
  }));
  return (
    <Autocomplete
      className="w-[256px]"
      defaultValue="rust"
      placeholder="Pick one"
      selectionMode="single"
    >
      <Label>Language</Label>
      <Autocomplete.Trigger className="hover:bg-accent-soft">
        <Autocomplete.Value />
        <Autocomplete.ClearButton className="hover:bg-danger-soft" />
        <Autocomplete.Indicator />
      </Autocomplete.Trigger>
      <Autocomplete.Popover>
        <Autocomplete.Filter filter={contains}>
          <SearchField aria-label="Search" variant="secondary">
            <SearchField.Group>
              <SearchField.SearchIcon />
              <SearchField.Input placeholder="Search..." />
              <SearchField.ClearButton />
            </SearchField.Group>
          </SearchField>
          <ListBox items={items}>
            {(item) => (
              <ListBox.Item id={item.id} textValue={item.name}>
                {item.name}
                <ListBox.ItemIndicator />
              </ListBox.Item>
            )}
          </ListBox>
        </Autocomplete.Filter>
      </Autocomplete.Popover>
    </Autocomplete>
  );
}
