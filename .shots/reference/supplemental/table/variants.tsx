import React from "react";

import { Table, Chip } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col w-full gap-3">
      {(["primary", "secondary"] as const).map((variant) => (
        <Table key={variant} variant={variant}>
          <Table.ScrollContainer>
            <Table.Content aria-label="Team">
              <Table.Header>
                <Table.Column isRowHeader>Name</Table.Column>
                <Table.Column>Role</Table.Column>
                <Table.Column>Status</Table.Column>
              </Table.Header>
              <Table.Body>
                <Table.Row id="0">
                  <Table.Cell>Tony Reichert</Table.Cell>
                  <Table.Cell>CEO</Table.Cell>
                  <Table.Cell>
                    <Chip size="sm" color="success">
                      Active
                    </Chip>
                  </Table.Cell>
                </Table.Row>
                <Table.Row id="1">
                  <Table.Cell>Zoey Lang</Table.Cell>
                  <Table.Cell>Tech Lead</Table.Cell>
                  <Table.Cell>
                    <Chip size="sm" color="warning">
                      Paused
                    </Chip>
                  </Table.Cell>
                </Table.Row>
                <Table.Row id="2">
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
      ))}
    </div>
  );
}
