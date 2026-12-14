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
  ChevronUp,
  PanelLeft,
} from "lucide-react";
// Sidebar is a native extension. Compare the expanded layout using HeroUI list sections.
import { ListBox, Label, Header, Button } from "@heroui/react";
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
      <div className="flex w-[220px] flex-col gap-2 bg-surface border-r border-border p-2 text-sm">
        <div className="px-2 py-1 font-semibold">Acme Inc.</div>
        <ListBox
          aria-label="Sidebar"
          className="flex-1 overflow-y-auto p-0"
          selectionMode="single"
          defaultSelectedKeys={["home"]}
          disabledKeys={["archive"]}
          onSelectionChange={(keys) => {
            if (keys !== "all" && keys.size) setActive(String([...keys][0]));
          }}
        >
          {sections.map(([label, items]) => (
            <ListBox.Section key={label} aria-label={label || "Main"}>
              {label ? (
                <Header className="flex items-center justify-between">
                  {label}
                  {label === "Projects" && <ChevronUp size={12} />}
                </Header>
              ) : null}
              {items.map(([name, Icon]) => (
                <ListBox.Item
                  id={name.toLowerCase()}
                  key={name}
                  textValue={name}
                  className="h-8 selected:bg-accent-soft selected:text-accent"
                >
                  <Icon size={16} />
                  <Label>{name}</Label>
                  {name === "Inbox" && <span className="ms-auto">12</span>}
                </ListBox.Item>
              ))}
            </ListBox.Section>
          ))}
        </ListBox>
        <Button
          isIconOnly
          aria-label="Collapse sidebar"
          className="size-7 min-w-7 self-end"
          variant="tertiary"
        >
          <PanelLeft size={14} />
        </Button>
      </div>
      <div className="p-5 text-muted">Page: {active}</div>
    </div>
  );
}
