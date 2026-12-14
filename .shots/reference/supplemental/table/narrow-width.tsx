import React from "react";

import { Table } from "@heroui/react";
export default function Reference() {
  return (
    <div className="w-[320px] max-w-full">
      <Table>
        <Table.ScrollContainer>
          <Table.Content aria-label="Team" className="min-w-[500px]">
            <Table.Header>
              <Table.Column isRowHeader style={{ width: 180 }}>
                Name
              </Table.Column>
              <Table.Column style={{ width: 150 }}>Role</Table.Column>
              <Table.Column style={{ width: 170 }}>Department</Table.Column>
            </Table.Header>
            <Table.Body>
              <Table.Row id="0">
                <Table.Cell>Tony Reichert</Table.Cell>
                <Table.Cell>CEO</Table.Cell>
                <Table.Cell>Sales</Table.Cell>
              </Table.Row>
              <Table.Row id="1">
                <Table.Cell>Zoey Lang</Table.Cell>
                <Table.Cell>Tech Lead</Table.Cell>
                <Table.Cell>Engineering</Table.Cell>
              </Table.Row>
              <Table.Row id="2">
                <Table.Cell>Jane Fisher</Table.Cell>
                <Table.Cell>Designer</Table.Cell>
                <Table.Cell>Design</Table.Cell>
              </Table.Row>
            </Table.Body>
          </Table.Content>
        </Table.ScrollContainer>
      </Table>
    </div>
  );
}
