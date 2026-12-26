// The preview, with a long list that has to open upwards and has disabled options, and a disabled
// combobox, beside it.
import {
  Combobox,
  ComboboxContent,
  ComboboxInput,
  ComboboxItem,
  ComboboxList,
  ComboboxTrigger,
} from "@/components/motion/combobox";
import { ComboboxPreview } from "@/components/previews/motion/combobox.preview";

const cities = Array.from({ length: 150 }, (_, nth) => `City ${nth + 1}`);

export default function Story() {
  return (
    <div className="relative flex h-full w-full items-center justify-center">
      <ComboboxPreview />
      <div className="absolute bottom-4 left-4 w-60">
        <Combobox defaultValue="City 2">
          <ComboboxTrigger>
            <ComboboxInput />
          </ComboboxTrigger>
          <ComboboxContent>
            <ComboboxList>
              {cities.map((city, nth) => (
                <ComboboxItem key={city} value={city} disabled={nth % 4 === 2}>
                  {city}
                </ComboboxItem>
              ))}
            </ComboboxList>
          </ComboboxContent>
        </Combobox>
      </div>
      <div className="absolute top-4 right-4 w-60">
        <Combobox disabled defaultValue="City 2">
          <ComboboxTrigger>
            <ComboboxInput />
          </ComboboxTrigger>
          <ComboboxContent>
            <ComboboxList>
              <ComboboxItem value="City 2">City 2</ComboboxItem>
            </ComboboxList>
          </ComboboxContent>
        </Combobox>
      </div>
    </div>
  );
}
