import React from "react";

import { Pagination } from "@heroui/react";
export default function Reference() {
  const [page, setPage] = React.useState(1);
  return (
    <Pagination>
      <Pagination.Content>
        <Pagination.Item>
          <Pagination.Previous
            aria-label="Previous"
            isDisabled={page === 1}
            onPress={() => setPage(page - 1)}
          >
            <Pagination.PreviousIcon />
          </Pagination.Previous>
        </Pagination.Item>
        {[1, 2, null, 8].map((p) => (
          <Pagination.Item key={p ?? "gap"}>
            {p === null ? (
              <Pagination.Ellipsis />
            ) : (
              <Pagination.Link
                isDisabled={p === 5}
                isActive={p === page}
                onPress={() => setPage(p)}
              >
                {p}
              </Pagination.Link>
            )}
          </Pagination.Item>
        ))}
        <Pagination.Item>
          <Pagination.Next aria-label="Next" isDisabled={true} onPress={() => setPage(page + 1)}>
            <Pagination.NextIcon />
          </Pagination.Next>
        </Pagination.Item>
      </Pagination.Content>
    </Pagination>
  );
}
