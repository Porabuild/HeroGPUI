import React from "react";
import { now } from "@internationalized/date";
import { Calendar } from "@heroui/react";
export default function Reference() {
  const today = now("UTC");
  return (
    <Calendar
      aria-label="Event date"
      minValue={today.set({ day: 5 })}
      maxValue={today.set({ day: 24 })}
      isDateUnavailable={(date) => date.day % 7 === 0}
    >
      <Calendar.Header>
        <Calendar.Heading />
        <Calendar.NavButton slot="previous" />
        <Calendar.NavButton slot="next" />
      </Calendar.Header>
      <Calendar.Grid>
        <Calendar.GridHeader>
          {(day) => <Calendar.HeaderCell>{day}</Calendar.HeaderCell>}
        </Calendar.GridHeader>
        <Calendar.GridBody>{(date) => <Calendar.Cell date={date} />}</Calendar.GridBody>
      </Calendar.Grid>
    </Calendar>
  );
}
