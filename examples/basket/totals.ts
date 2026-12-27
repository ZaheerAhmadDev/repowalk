// This fixture demonstrates possible value transfers. It need not run.
export class Basket {
  save(price: number, quantity: number, fee: number) {
    const subtotal = price * quantity;
    const total = "" + (subtotal + fee);
    localStorage.setItem("cart.total", total);
    return total;
  }

  load() {
    const saved = localStorage.getItem("cart.total");
    return saved;
  }
}
