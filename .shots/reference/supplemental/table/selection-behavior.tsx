import React from "react";

import { Table, Chip, Checkbox } from "@heroui/react";
export default function Reference() {
  return (
    <Table>
      <Table.ScrollContainer>
        <Table.Content
          aria-label="Team"
          selectionMode="multiple"
          selectionBehavior="replace"
          defaultSelectedKeys={["0"]}
          disallowEmptySelection
        >
          <Table.Header>
            <Table.Column className="pe-0">
              <Checkbox slot="selection" aria-label="Select all">
                <Checkbox.Content>
                  <Checkbox.Control>
                    <Checkbox.Indicator />
                  </Checkbox.Control>
                </Checkbox.Content>
              </Checkbox>
            </Table.Column>
            <Table.Column isRowHeader>Name</Table.Column>
            <Table.Column>Role</Table.Column>
            <Table.Column>Status</Table.Column>
          </Table.Header>
          <Table.Body>
            <Table.Row id="0">
              <Table.Cell className="pe-0">
                <Checkbox slot="selection" aria-label="Select Tony Reichert">
                  <Checkbox.Content>
                    <Checkbox.Control>
                      <Checkbox.Indicator />
                    </Checkbox.Control>
                  </Checkbox.Content>
                </Checkbox>
              </Table.Cell>
              <Table.Cell>Tony Reichert</Table.Cell>
              <Table.Cell>CEO</Table.Cell>
              <Table.Cell>
                <Chip size="sm" color="success">
                  Active
                </Chip>
              </Table.Cell>
            </Table.Row>
            <Table.Row id="1">
              <Table.Cell className="pe-0">
                <Checkbox slot="selection" aria-label="Select Zoey Lang">
                  <Checkbox.Content>
                    <Checkbox.Control>
                      <Checkbox.Indicator />
                    </Checkbox.Control>
                  </Checkbox.Content>
                </Checkbox>
              </Table.Cell>
              <Table.Cell>Zoey Lang</Table.Cell>
              <Table.Cell>Tech Lead</Table.Cell>
              <Table.Cell>
                <Chip size="sm" color="warning">
                  Paused
                </Chip>
              </Table.Cell>
            </Table.Row>
            <Table.Row id="2">
              <Table.Cell className="pe-0">
                <Checkbox slot="selection" aria-label="Select Jane Fisher">
                  <Checkbox.Content>
                    <Checkbox.Control>
                      <Checkbox.Indicator />
                    </Checkbox.Control>
                  </Checkbox.Content>
                </Checkbox>
              </Table.Cell>
              <Table.Cell>Jane Fisher</Table.Cell>
              <Table.Cell>Designer</Table.Cell>
              <Table.Cell>
                <Chip size="sm" color="danger">
                  Vacation
                </Chip>
              </Table.Cell>
            </Table.Row>
          </Table.Body>
        </Table.Content>
      </Table.ScrollContainer>
    </Table>
  );
}
