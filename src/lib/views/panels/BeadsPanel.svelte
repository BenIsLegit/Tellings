<script lang="ts">
  import Group from "$lib/components/Group.svelte";
  import Setting from "$lib/components/Setting.svelte";
  import { editor } from "$lib/stores/editor.svelte";

  // The beads come with the prayer: change the prayer under Prayers.
  let devotion = $derived<string>(editor.setup?.prayers?.devotion ?? "rosary");
</script>

<div data-testid="beads-panel">
  <Group title="Which beads" testid="beads-kind-group">
    <div class="rounded-md border border-edge bg-canvas p-3 text-sm leading-relaxed text-ink-secondary" data-testid="beads-kind-note">
      {#if devotion === "jesus-prayer"}
        <p class="font-medium text-ink">Prayer rope. 33 knots.</p>
        <p class="mt-1 text-ink-muted">A loop of 33 knots, joined at a knotted cross. The Jesus Prayer is said once on each knot. Ropes of 50 and 100 knots, and ropes with beads between the knots, are not drawn yet.</p>
      {:else if devotion === "own"}
        <p class="font-medium text-ink">No beads.</p>
        <p class="mt-1 text-ink-muted">Your own prayers are said in order, with nothing to hold. The space for the beads holds a picture, or the name of the part.</p>
      {:else}
        <p class="font-medium text-ink">Five-decade rosary. 59 beads.</p>
        <p class="mt-1 text-ink-muted">A crucifix. Five beads above it: one big, three small, one big. The medal. Five sets of ten, with a big bead between sets.</p>
      {/if}
      <p class="mt-1 text-ink-muted">The beads come with the prayer. Pick the prayer under Prayers. Other kinds of beads are not built yet. Each one has to be checked against a source its own tradition trusts first.</p>
    </div>
    {#if devotion !== "own"}
      <Setting path="beads.direction" label="Which way you go" kind="select" options={[["right-first", "Up the right side first"], ["left-first", "Up the left side first"]]} />
    {/if}
  </Group>

  {#if devotion !== "own"}
    <Group title={devotion === "rosary" ? "The medal and the cross" : "The cross"} testid="beads-ends-group">
      {#if devotion === "rosary"}
        <Setting path="beads.medal" label="The medal" kind="select" options={[["plain", "Plain medal"], ["st-benedict", "St. Benedict medal"], ["miraculous", "Miraculous Medal"]]} />
      {/if}
      <Setting
        path="beads.cross"
        label="What hangs at the end"
        kind="select"
        options={[
          ["latin", "Latin crucifix"],
          ["st-benedict", "St. Benedict crucifix"],
          ["orthodox", "Orthodox three-bar cross"],
          ["greek", "Greek cross, equal arms"],
          ["celtic", "Celtic cross"],
          ["san-damiano", "San Damiano cross"],
          ["knotted", "Knotted cross"],
          ["tassel", "Tassel"],
          ["medal", "A medal"],
        ]}
      />
    </Group>

    <Group title="The look" testid="beads-look-group">
      <Setting
        path="beads.style"
        label="Material"
        kind="select"
        options={[["outline", "Plain outline (first video)"], ["wood", "Wood"], ["glass", "Glass"], ["stone", "Stone"], ["pearl", "Pearl"], ["metal", "Metal"], ["knots", "Knots of wool"]]}
        help="Whatever the material, the bead you are on is always the marker color."
      />
      <Setting path="beads.color" label="Bead color" kind="color" fallback="#9A6B43" help="Leave empty for the usual color of the material. Plain outline uses the text color." />
      <Setting path="beads.size" label="Bead size" kind="number" min={0.6} max={1.4} step={0.05} unit="x" />
      <Setting path="beads.cord" label="Chain or cord" kind="select" options={[["chain", "Fine chain"], ["cord", "Thicker cord"]]} />
      <Setting path="beads.cordColor" label="Chain color" kind="color" fallback="#34425F" />
    </Group>
  {/if}
</div>
