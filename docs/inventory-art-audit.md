# Inventory art audit

The optional audit renders the real in-game inventory portraits into contact sheets. It does not start the game, change profiles, use other artists' assets or add a menu.

    SPARK_INVENTORY_ART_ATLAS=/tmp/sparkshaft-art cargo test --locked --bin sparkshaft stock_catalog_metadata_covers_each_playable_item_class_once
    python3 tools/inventory_atlas_png.py /tmp/sparkshaft-art

Each page is rasterized at 1536×864 with production painters. Files ending in -2x.png are nearest-neighbor 768×432 review copies, not source art. The TSV includes full names, IDs, page and cell locations and a category/source marker. Weapon catalog depth describes its definition, not loot probabilities or ownership. Stack quantities and rarity are not separate drawings.
