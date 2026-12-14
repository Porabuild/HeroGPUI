import React from "react";

import { Table, Checkbox } from "@heroui/react";
export default function Reference() {
  return (
    <div className="flex flex-col w-full gap-3">
      <div className="w-[520px] max-w-full">
        <Table>
          <Table.ScrollContainer>
            <Table.Content aria-label="Team" selectionMode="multiple" className="min-w-[900px]">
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
                <Table.Column isRowHeader minWidth={180} className="sticky left-0">
                  Name
                </Table.Column>
                <Table.Column minWidth={180}>Role</Table.Column>
                <Table.Column minWidth={180}>Department</Table.Column>
                <Table.Column minWidth={180}>Location</Table.Column>
                <Table.Column minWidth={180}>Status</Table.Column>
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
                  <Table.Cell className="sticky left-0">Tony Reichert</Table.Cell>
                  <Table.Cell>CEO</Table.Cell>
                  <Table.Cell>Leadership</Table.Cell>
                  <Table.Cell>New York</Table.Cell>
                  <Table.Cell>Active</Table.Cell>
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
                  <Table.Cell className="sticky left-0">Zoey Lang</Table.Cell>
                  <Table.Cell>Tech Lead</Table.Cell>
                  <Table.Cell>Engineering</Table.Cell>
                  <Table.Cell>London</Table.Cell>
                  <Table.Cell>Active</Table.Cell>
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
                  <Table.Cell className="sticky left-0">Jane Fisher</Table.Cell>
                  <Table.Cell>Designer</Table.Cell>
                  <Table.Cell>Design</Table.Cell>
                  <Table.Cell>Berlin</Table.Cell>
                  <Table.Cell>Away</Table.Cell>
                </Table.Row>
              </Table.Body>
            </Table.Content>
          </Table.ScrollContainer>
        </Table>
      </div>
    </div>
  );
}
