// The preview, and beside it calendars in the page: with a summary, presets, closed weekends and a
// range over a month's end, and one of a single date that is disabled.
import { DateRangePicker } from "@/components/motion/date-range-picker";
import { DateRangePickerPreview } from "@/components/previews/motion/date-range-picker.preview";

const weekend = (date: string) => [0, 6].includes(new Date(`${date}T00:00:00Z`).getUTCDay());

export default function Story() {
  return (
    <div className="flex h-full w-full">
      <div className="flex h-full shrink-0 items-center justify-center" style={{ width: 800 }}>
        <DateRangePickerPreview />
      </div>
      <div className="flex flex-col gap-4 pt-2">
        <DateRangePicker
          defaultValue={{ from: "2028-02-28", to: "2028-03-02" }}
          isDateDisabled={weekend}
          presets={[
            { label: "Leap days", value: { from: "2028-02-28", to: "2028-03-01" } },
            { label: "New year", value: { from: "2026-12-31", to: "2027-01-01" } },
            { label: "Closed", value: { from: "2027-01-01", to: "2027-01-04" } },
          ]}
        />
        <DateRangePicker mode="single" disabled defaultValue={{ from: "2026-12-09" }} />
      </div>
    </div>
  );
}
