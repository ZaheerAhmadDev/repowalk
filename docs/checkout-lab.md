# RepoWalk checkout lab

[Watch the bilingual tutorial](https://hassanraza-ai.github.io/repowalk/tutorial.html) · [MP4](https://hassanraza-ai.github.io/repowalk/media/RepoWalk-Tutorial.mp4) · [English captions](../site/media/en.vtt) · [Urdu captions](../site/media/ur.vtt)

Spoken Urdu and English alternate throughout. Both subtitle tracks cover the full video. The narration uses synthetic voices.

## 1. Prepare the lab

Use a Bash terminal with Git, Rust 1.95+, Python 3, pip and venv. Already cloned RepoWalk? Start at the build command from its root. Use new sibling directories for the demo and virtual environment.

```sh
git clone https://github.com/hassanraza-ai/repowalk.git
cd repowalk
cargo build --release -p repowalk-gui
python3 scripts/tutorial_demo.py ../checkout-demo
python3 -m venv ../rw-env
source ../rw-env/bin/activate
python -m pip install pytest coverage
```

## 2. Open the desktop app

In a second terminal at the RepoWalk root, open the lab. In Changes, select shipping/quote.py. Compare architecture, then follow checkout.py to quote.py in Explore → Atlas. Turn off Group by component to see individual files.

```sh
./target/release/repowalk-gui ../checkout-demo
```

## 3. Measure the local order

Return to the first terminal. Run only the checkout test in this trusted lab. The API and browser files are examples for static analysis. The shipping module should report 75% with lines 10, 13 and 17 missing.

```sh
cd ../checkout-demo
python -m coverage run -m pytest -q test_checkout.py
python -m coverage report -m shipping/quote.py
python -m coverage lcov --include=shipping/quote.py -o ../local.info
```

## 4. Inspect the missing call

Copy all of ../local.info. With quote.py in focus, choose Runtime → Line coverage, paste the report and click Load coverage. Open Inspector → Run. Select L13 to see where the local zone skips the fee. “Test unknown” means the file has no per-test label. A zero means the line was missed during this run.

![Before · 9 of 12 statements covered](../site/media/before.webp)

## 5. Test the international rate

Append this function to test_checkout.py with two blank lines above it. Keep the existing test. The same notebook costs 350 cents to ship locally. For international delivery, add 500 cents for the zone and 15 for the new surcharge.

```python
def test_international():
    result = checkout([("Notebook", 1, 350)], "international")
    assert result["postage"] == 865
```

## 6. Verify both prices

Save and rerun from checkout-demo. Replace the report in Runtime with ../after.info. Both tests should pass. Lines 13 and 17 now have hits, leaving line 10 uncovered. For practice, try an empty basket and predict the postage first.

```sh
python -m coverage run -m pytest -q test_checkout.py
python -m coverage report -m shipping/quote.py
python -m coverage lcov --include=shipping/quote.py -o ../after.info
```

![After · 11 of 12 statements covered](../site/media/after.webp)
