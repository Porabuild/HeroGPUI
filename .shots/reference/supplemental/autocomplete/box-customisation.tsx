import React from "react";

import { Autocomplete, Label, ListBox, SearchField, useFilter } from "@heroui/react";
export default function Reference() {
  const { contains } = useFilter({ sensitivity: "base" });
  const items = ["Rust", "TypeScript", "Python", "Go", "Swift", "Kotlin"].map((name) => ({
    id: name.toLowerCase(),
    name,
  }));
  return (
    <Autocomplete className="w-[256px]" placeholder="Pick one" selectionMode="single">
      <Label>Compact</Label>
      <Autocomplete.Trigger
        style={{
          height: 28,
          minHeight: 28,
          paddingInline: 4,
          background: "transparent",
          border: 0,
          boxShadow: "none",
          fontFamily: "monospace",
        }}
      >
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
              <ListBox.Item
                id={item.id}
                textValue={item.name}
                className="font-mono py-0.5 px-4 hover:bg-accent-soft"
              >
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
