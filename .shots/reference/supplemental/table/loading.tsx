import React from "react";

import { Table, Chip, Spinner } from "@heroui/react";
export default function Reference() {
  return (
    <Table>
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
            <Table.LoadMore isLoading onLoadMore={() => {}}>
              <Table.LoadMoreContent className="text-[13px] text-muted">
                <Spinner size="sm" />
                Loading…
              </Table.LoadMoreContent>
            </Table.LoadMore>
          </Table.Body>
        </Table.Content>
      </Table.ScrollContainer>
    </Table>
  );
}
