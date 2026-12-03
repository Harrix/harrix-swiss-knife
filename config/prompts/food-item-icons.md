Assign one Lucide icon id to each food catalog item.

Return **only rows** in TSV format (two tab-separated columns, no headers, no markdown):

```text
Name	lucide-id
```

- **Name** — exact copy of the source name from the list (character for character).
- **lucide-id** — one id from the allowed catalog below (kebab-case).

Allowed icons by category (pick the closest match):

```text
{{ICON_CATALOG}}
```

Rules:

- One TSV row per unique name in the list.
- Use only ids listed above.
- Prefer category fit: drinks → coffee/cup-soda/glass-water/milk/wine/beer; greens → leaf/salad/carrot; fruit → apple/banana/cherry/citrus/grape; meat → beef/drumstick; fish → fish; dairy/eggs → egg/milk; bakery → wheat/croissant/sandwich/cookie; sweets → candy/ice-cream-cone; prepared dishes → utensils/soup/pizza/cooking-pot.
- Do not add explanations, headers, or markdown wrappers.

List of names (one per line):

```text
{{FOOD_NAMES}}
```
