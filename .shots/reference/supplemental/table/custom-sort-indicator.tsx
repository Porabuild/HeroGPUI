import React from "react";

import { Table } from "@heroui/react";
export default function Reference() {
  return (
    <Table>
      <Table.ScrollContainer>
        <Table.Content
          aria-label="Team"
          sortDescriptor={{ column: "name", direction: "ascending" }}
        >
          <Table.Header>
            <Table.Column isRowHeader allowsSorting id="name">
              Name <span className="text-[11px]">▲</span>
            </Table.Column>
            <Table.Column>Role</Table.Column>
          </Table.Header>
          <Table.Body>
            <Table.Row id="0">
              <Table.Cell>Tony Reichert</Table.Cell>
              <Table.Cell>CEO</Table.Cell>
            </Table.Row>
            <Table.Row id="1">
              <Table.Cell>Zoey Lang</Table.Cell>
              <Table.Cell>Tech Lead</Table.Cell>
            </Table.Row>
          </Table.Body>
        </Table.Content>
      </Table.ScrollContainer>
    </Table>
  );
}
