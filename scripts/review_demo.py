"""Create a disposable, deliberately imperfect code review fixture. Never execute it."""
from pathlib import Path
import os
import subprocess
import sys

BASE = {
    "estimate.py": '''"""Preview shipping without reserving stock."""
import shipping.quote


def estimate(items):
    return shipping.quote.quote_shipping(items, "local")
''',
    "main.py": '''"""Run the order-to-dispatch example with a sample basket."""
import orders.checkout
import shipping.label


def main():
    basket = [("Field notebook", 3, 450), ("Pencil", 1, 35)]
    order = orders.checkout.checkout(basket, "local")
    shipping.label.print_label(order)


if __name__ == "__main__":
    main()
''',
    "orders/checkout.py": '''"""Assemble a shipment and reserve its stock."""
import shipping.quote
import orders.stock
import orders.receipt


def checkout(items, zone):
    """Validate stock, calculate postage, then issue a receipt."""
    orders.stock.reserve(items)
    postage = shipping.quote.quote_shipping(items, zone)
    return orders.receipt.receipt(items, postage)
''',
    "orders/receipt.py": '''"""Summarize a basket for the dispatch desk."""


def receipt(items, postage):
    return {"items": items, "postage": postage}
''',
    "orders/stock.py": '''"""Reject orders with invalid quantities."""


def reserve(items):
    for name, quantity, grams in items:
        if quantity < 1:
            raise ValueError(name)
''',
    "shipping/label.py": '''"""Format and print a dispatch label."""


def print_label(order):
    cents = order["postage"]
    print(f"Postage: {cents / 100:.2f}")
''',
    "shipping/quote.py": '''"""Postage rules shared by checkout and the shipping estimator."""
import shipping.weight
import shipping.rates


def quote_shipping(items, zone):
    """Return shipping in cents, including any regional surcharge."""
    grams = shipping.weight.total_weight(items)
    if grams == 0:
        return 0
    postage = shipping.rates.base_rate(grams)
    if zone != "local":
        postage += shipping.rates.zone_fee(zone)
    return postage
''',
    "shipping/rates.py": '''"""Weight bands and regional fees in cents."""


def base_rate(grams):
    if grams <= 500:
        return 350
    if grams <= 2000:
        return 650
    return 1200


def zone_fee(zone):
    return 200 if zone == "regional" else 500
''',
    "shipping/weight.py": '''"""Combine quantities and unit weights."""


def total_weight(items):
    grams = 0
    for name, quantity, weight in items:
        grams += quantity * weight
    return grams
''',
}

PATCH = {
    "orders/stock.py": '''"""Reject orders with invalid quantities."""


def reserve(items):
    for name, quantity, grams in items:
        if quantity < 1:
            raise ValueError(name)

def reserve(item):
    return item.count > 0
''',
    "shipping/quote.py": '''"""Postage rules shared by checkout and the shipping estimator."""
import shipping.weight
import shipping.rates


def quote_shipping(items, zone):
    """Return shipping in cents, including any regional surcharge."""
    grams = shipping.weight.total_weight(items)
    if grams == 0:
        return 0
    postage = shipping.rates.base_rate(grams)
    if zone != "local":
        postage += international_fee(zone)
    return postage

def international_fee(zone):
    return shipping.rates.zone_fee(zone) + 15
''',
    "api.py": '''"""HTTP entry point for placing orders."""
import os
from orders.checkout import checkout


@app.post("/checkout")
def place_order(items):
    zone = os.getenv("SHIPPING_ZONE", "local")
    order = checkout(items, zone)
    db.table("orders").insert(order)
    Order.objects.filter(zone=zone)
    return order


class Order(models.Model):
    pass
''',
    "client.ts": '''async function submitOrder(items: string[]) {
  if (flags.enabled("new_checkout")) {
    return fetch("/checkout", {method: "POST", body: JSON.stringify(items)});
  }
}

button.addEventListener("click", () => submitOrder(cart));
''',
    "test_checkout.py": '''from orders.checkout import checkout


def test_checkout():
    result = checkout([("Notebook", 1, 350)], "local")
    assert result is not None
''',
}


def create(destination, *, patch=PATCH):
    destination.mkdir(parents=True, exist_ok=False)
    # Do not inherit a parent worktree or its index when run from a hook.
    env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}

    def git(*args):
        subprocess.run(["git", "-c", "user.name=Example", "-c", "user.email=demo@example.invalid",
                        "-c", "commit.gpgsign=false", "-c", "core.hooksPath=" + os.devnull,
                        *args], cwd=destination, env=env, check=True)

    for files in (BASE, patch):
        for name, source in files.items():
            path = destination / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(source, encoding="utf-8")
        if files is BASE:
            git("init", "-q")
            git("add", "-f", "--", *BASE)
            git("commit", "-qm", "Initial shipping and checkout logic")
    print(destination.resolve())


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("Supply a new directory for the example.")
    create(Path(sys.argv[1]))
