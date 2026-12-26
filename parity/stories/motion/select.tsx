// The preview, with a long list that has to open upwards and has disabled options, and a disabled
// select, beside it.
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/motion/select";
import { SelectPreview } from "@/components/previews/motion/select.preview";

const cities = Array.from({ length: 150 }, (_, nth) => `City ${nth + 1}`);

export default function Story() {
  return (
    <div className="relative flex h-full w-full items-center justify-center">
      <SelectPreview />
      <div className="absolute bottom-4 left-4 w-60">
        <Select defaultValue="City 62">
          <SelectTrigger>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {cities.map((city, nth) => (
              <SelectItem key={city} value={city} disabled={nth % 4 === 2}>
                {city}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>
      <div className="absolute top-4 right-4 w-60">
        <Select disabled>
          <SelectTrigger>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="one">One</SelectItem>
          </SelectContent>
        </Select>
      </div>
    </div>
  );
}
