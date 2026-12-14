import React from "react";

import { Table, TableLayout, Virtualizer, Spinner } from "@heroui/react";
export default function Reference() {
  const first = [
    "Emma",
    "Liam",
    "Olivia",
    "Noah",
    "Ava",
    "James",
    "Sophia",
    "Oliver",
    "Isabella",
    "Lucas",
    "Mia",
    "Ethan",
    "Charlotte",
    "Mason",
    "Amelia",
    "Logan",
    "Harper",
    "Alexander",
    "Ella",
    "Benjamin",
  ];
  const last = [
    "Smith",
    "Johnson",
    "Williams",
    "Brown",
    "Jones",
    "Garcia",
    "Miller",
    "Davis",
    "Rodriguez",
    "Martinez",
    "Anderson",
    "Taylor",
    "Thomas",
    "Jackson",
    "White",
    "Harris",
    "Clark",
    "Lewis",
    "Robinson",
    "Walker",
  ];
  const users = Array.from({ length: 1000 }, (_, i) => {
    const name = first[i % first.length] + " " + last[Math.floor(i / first.length) % last.length];
    return { id: "user-" + i, name, email: name.toLowerCase().replace(" ", ".") + "@acme.com" };
  });
  return (
    <Virtualizer layout={TableLayout} layoutOptions={{ estimatedRowHeight: 44, loaderHeight: 44 }}>
      <Table>
        <Table.ScrollContainer>
          <Table.Content aria-label="Users" className="h-[320px] overflow-auto">
            <Table.Header>
              <Table.Column isRowHeader>Name</Table.Column>
              <Table.Column>Email</Table.Column>
            </Table.Header>
            <Table.Body>
              <Table.Collection items={users}>
                {(user) => (
                  <Table.Row>
                    <Table.Cell>
                      <div className="flex flex-col">
                        {user.name}
                        {Number(user.id.slice(5)) % 3 === 0 && (
                          <span className="text-xs">Signed up this week</span>
                        )}
                      </div>
                    </Table.Cell>
                    <Table.Cell>{user.email}</Table.Cell>
                  </Table.Row>
                )}
              </Table.Collection>
              <Table.LoadMore isLoading onLoadMore={() => {}}>
                <Table.LoadMoreContent>
                  <Spinner size="sm" />
                  Loading…
                </Table.LoadMoreContent>
              </Table.LoadMore>
            </Table.Body>
          </Table.Content>
        </Table.ScrollContainer>
      </Table>
    </Virtualizer>
  );
}
