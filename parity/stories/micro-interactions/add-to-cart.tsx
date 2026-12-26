import { AddToCart } from "@/components/motion/add-to-cart";
import { AddToCartPreview } from "@/components/previews/micro-interactions/add-to-cart.preview";
export default function Story() {
  return (
    <div style={{ display: "grid", gridTemplateColumns: "180px 180px", gridAutoRows: 60, alignItems: "center", justifyItems: "center" }}>
      <AddToCartPreview />
      <AddToCart defaultQuantity={2} max={3} />
      <AddToCart defaultQuantity={1200} max={2000} disabled />
      <AddToCart morphWidth={false} className="w-44" />
    </div>
  );
}
