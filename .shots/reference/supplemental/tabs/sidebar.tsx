import React from "react";
import {
  House,
  Inbox,
  Calendar,
  Archive,
  Globe,
  LayoutDashboard,
  Users,
  Settings,
} from "lucide-react";
// Sidebar is a native extension. Compare the expanded layout using HeroUI list sections.
import { ListBox, Label, Header } from "@heroui/react";
export default function Reference() {
  const [active, setActive] = React.useState("home");
  const sections: [string, [string, typeof House][]][] = [
    [
      "",
      [
        ["Home", House],
        ["Inbox", Inbox],
        ["Calendar", Calendar],
        ["Archive", Archive],
      ],
    ],
    [
      "Projects",
      [
        ["Website", Globe],
        ["Dashboard", LayoutDashboard],
      ],
    ],
    [
      "Account",
      [
        ["Team", Users],
        ["Settings", Settings],
      ],
    ],
  ];
  return (
    <div className="flex h-[420px] w-[560px] overflow-hidden rounded-xl border border-border">
      <div className="w-[220px] border-r border-border p-2 text-sm">
        <div className="px-2 py-1 font-semibold">Acme Inc.</div>
        <ListBox
          aria-label="Sidebar"
          className="p-0"
          selectionMode="single"
          defaultSelectedKeys={["home"]}
          disabledKeys={["archive"]}
          onSelectionChange={(keys) => {
            if (keys !== "all" && keys.size) setActive(String([...keys][0]));
          }}
        >
          {sections.map(([label, items]) => (
            <ListBox.Section key={label} aria-label={label || "Main"}>
              {label ? <Header>{label}</Header> : null}
              {items.map(([name, Icon]) => (
                <ListBox.Item id={name.toLowerCase()} key={name} textValue={name} className="h-8">
                  <Icon size={16} />
                  <Label>{name}</Label>
                  {name === "Inbox" && <span className="ms-auto">12</span>}
                </ListBox.Item>
              ))}
            </ListBox.Section>
          ))}
        </ListBox>
      </div>
      <div className="p-5 text-muted">Page: {active}</div>
    </div>
  );
}
