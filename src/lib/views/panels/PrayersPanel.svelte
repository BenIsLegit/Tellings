<script lang="ts">
  import { ArrowDown, ArrowUp, Plus, Trash2 } from "lucide-svelte";
  import Button from "$lib/components/Button.svelte";
  import Group from "$lib/components/Group.svelte";
  import LinesInput from "$lib/components/LinesInput.svelte";
  import NumberInput from "$lib/components/NumberInput.svelte";
  import Select from "$lib/components/Select.svelte";
  import Setting from "$lib/components/Setting.svelte";
  import TextInput from "$lib/components/TextInput.svelte";
  import Toggle from "$lib/components/Toggle.svelte";
  import { editor } from "$lib/stores/editor.svelte";
  import { options } from "$lib/stores/options.svelte";

  let prayers = $derived(editor.setup?.prayers ?? {});
  let devotion = $derived<string>(prayers.devotion ?? "rosary");
  let rosary = $derived(devotion === "rosary");
  let chaplet = $derived(devotion === "chaplet");
  let custom = $derived(prayers.mysteries === "custom");
  let customItems = $derived<string[]>([0, 1, 2, 3, 4].map((i) => prayers.custom?.items?.[i] ?? ""));

  // Your own wording, one prayer at a time.
  let wordingKey = $state("hailmary");
  let builtIn = $derived(options.value?.prayers.find((p) => p.key === wordingKey)?.lines ?? []);
  let ownWording = $derived<string[] | undefined>(prayers.wording?.[wordingKey]);

  function setCustomItem(i: number, text: string) {
    const items = [...customItems];
    items[i] = text;
    editor.setFor("prayers.custom.items", null, items);
  }

  function setWording(lines: string[]) {
    if (lines.length === 0 || lines.join("\n") === builtIn.join("\n")) editor.resetFor(`prayers.wording.${wordingKey}`, null);
    else editor.setFor(`prayers.wording.${wordingKey}`, null, lines);
  }

  // Extra prayers at the start or the end.
  function extras(where: "extraStart" | "extraEnd"): { title: string; lines: string[] }[] {
    return prayers[where] ?? [];
  }
  function setExtras(where: "extraStart" | "extraEnd", list: { title: string; lines: string[] }[]) {
    if (list.length === 0) editor.resetFor(`prayers.${where}`, null);
    else editor.setFor(`prayers.${where}`, null, list);
  }

  const EXTRAS = [
    ["extraStart", "Extra prayers at the start", "Said after the opening Sign of the Cross."],
    ["extraEnd", "Extra prayers at the end", "Said on the medal, before the final Sign of the Cross."],
  ] as const;

  let setItems = $derived(options.value?.sets.find((s) => s.key === editor.plan?.setKey)?.items ?? []);

  // Your own prayers, in order. Each is your own words, a prayer the tool
  // knows, or a time of silence. Only what differs from the usual is kept.
  type OwnPrayer = { part?: string | null; prayer?: string | null; title?: string; lines?: string[]; say?: string | null; times?: number; lineByLine?: boolean; silence?: number };
  let own = $derived<OwnPrayer[]>(prayers.own ?? []);

  function tidy(p: OwnPrayer): OwnPrayer {
    const out: OwnPrayer = {};
    if (p.part?.trim()) out.part = p.part.trim();
    if (p.prayer) out.prayer = p.prayer;
    if (p.title?.trim()) out.title = p.title.trim();
    if (p.lines?.length) out.lines = p.lines;
    if (p.say?.trim()) out.say = p.say.trim();
    if (p.times && p.times !== 1) out.times = p.times;
    if (p.lineByLine) out.lineByLine = true;
    if (p.silence) out.silence = p.silence;
    return out;
  }
  function setOwn(list: OwnPrayer[]) {
    if (list.length === 0) editor.resetFor("prayers.own", null);
    else editor.setFor("prayers.own", null, list.map(tidy));
  }
  function changeOwn(i: number, patch: Partial<OwnPrayer>) {
    setOwn(own.map((p, j) => (j === i ? { ...p, ...patch } : p)));
  }
  function moveOwn(i: number, by: number) {
    const j = i + by;
    if (j < 0 || j >= own.length) return;
    const list = [...own];
    [list[i], list[j]] = [list[j], list[i]];
    setOwn(list);
  }
  function kindOf(p: OwnPrayer): string {
    if (p.prayer) return p.prayer;
    return (p.lines?.length ?? 0) === 0 && (p.silence ?? 0) > 0 ? "silence" : "own";
  }
  function setKind(i: number, kind: string) {
    if (kind === "own") changeOwn(i, { prayer: null });
    else if (kind === "silence") changeOwn(i, { prayer: null, title: "", lines: [], silence: own[i].silence || 30 });
    else changeOwn(i, { prayer: kind });
  }
  let kinds = $derived<[string, string][]>([["own", "My own words"], ...(options.value?.prayers ?? []).map((p) => [p.key, p.title] as [string, string]), ["silence", "Silence"]]);

  // Your own prayers on the rosary's beads: one prayer for each kind of bead.
  // Each is a prayer the tool knows, your own words, or (not the small beads) nothing.
  type BeadPrayer = { prayer?: string | null; title?: string; lines?: string[] };
  const BEADS = [
    ["small", "On each small bead", "jesus"],
    ["big", "On each big bead", "ourfather"],
    ["chain", "On the chain, after each ten", "glorybe"],
  ] as const;
  function beadPrayer(where: string): BeadPrayer {
    return prayers.chaplet?.[where] ?? {};
  }
  function beadKind(where: string, usual: string): string {
    const b = beadPrayer(where);
    if (b.prayer === "none") return b.title || b.lines?.length ? "own" : "none";
    return b.prayer ?? usual;
  }
  function setBeadKind(where: string, usual: string, kind: string) {
    if (kind === usual) editor.resetFor(`prayers.chaplet.${where}`, null);
    else if (kind === "none") editor.setFor(`prayers.chaplet.${where}`, null, { prayer: "none" });
    else if (kind === "own") editor.setFor(`prayers.chaplet.${where}`, null, { prayer: "none", title: beadPrayer(where).title || "My prayer", lines: beadPrayer(where).lines ?? [] });
    else editor.setFor(`prayers.chaplet.${where}`, null, { prayer: kind });
  }
  function changeBead(where: string, patch: BeadPrayer) {
    editor.setFor(`prayers.chaplet.${where}`, null, { prayer: "none", title: beadPrayer(where).title ?? "", lines: beadPrayer(where).lines ?? [], ...patch });
  }
  function beadKinds(where: string): [string, string][] {
    const known = (options.value?.prayers ?? []).map((p) => [p.key, p.title] as [string, string]);
    return [...known, ["own", "My own words"], ...(where === "small" ? [] : [["none", "Nothing"] as [string, string]])];
  }
  let decadeNames = $derived<string[]>([0, 1, 2, 3, 4].map((i) => prayers.custom?.items?.[i] ?? ""));
  let decadeFrom = $derived<string[]>([0, 1, 2, 3, 4].map((i) => prayers.custom?.references?.[i] ?? ""));
  function setDecade(what: "items" | "references", i: number, text: string) {
    const list = [...(what === "items" ? decadeNames : decadeFrom)];
    list[i] = text;
    if (list.every((t) => !t.trim())) editor.resetFor(`prayers.custom.${what}`, null);
    else editor.setFor(`prayers.custom.${what}`, null, list);
  }

  // A list of your own prayers needs one to start with, or there is nothing to make.
  function chooseDevotion(v: string) {
    if (v === "own" && own.length === 0) editor.setFor("prayers.own", null, [{ part: "Opening", prayer: "sign" }]);
    editor.setFor("prayers.devotion", null, v);
  }
</script>

<div data-testid="prayers-panel">
  <Group title="Which prayer" testid="prayers-devotion-group">
    <div class="flex items-center justify-between gap-3 py-2">
      <span class="text-sm text-ink">The prayer</span>
      <Select
        value={devotion}
        options={[
          ["rosary", "The rosary"],
          ["jesus-prayer", "The Jesus Prayer, on a prayer rope of 33 knots"],
          ["theotokos-rule", "The Rule of the Theotokos, on the rosary"],
          ["chaplet", "My own prayers, on the rosary's beads"],
          ["own", "My own prayers, in order"],
        ]}
        testid="prayers-devotion-select"
        onchange={chooseDevotion}
      />
    </div>
    <Setting path="prayers.title" label="Title on the opening card" kind="text" placeholder="The usual title" />
  </Group>

  {#if rosary}
    <Group title="The mysteries" testid="prayers-mysteries-group">
      <Setting
        path="prayers.mysteries"
        label="Which mysteries"
        kind="select"
        options={[
          ["today", "Today's (by the day of the week)"],
          ["joyful", "Joyful (Monday, Saturday)"],
          ["sorrowful", "Sorrowful (Tuesday, Friday)"],
          ["glorious", "Glorious (Wednesday, Sunday)"],
          ["luminous", "Luminous (Thursday)"],
          ["custom", "My own five meditations"],
        ]}
      />
      {#if custom}
        <div class="space-y-2 py-2" data-testid="prayers-custom">
          <p class="text-sm font-medium text-ink">Your five meditations</p>
          <TextInput value={prayers.custom?.name ?? ""} placeholder="A name, shown as “… Mysteries”" testid="prayers-custom-name-input" onchange={(v) => editor.setFor("prayers.custom.name", null, v)} />
          {#each customItems as item, i (i)}
            <TextInput value={item} placeholder="Decade {i + 1}" testid="prayers-custom-item-input" onchange={(v) => setCustomItem(i, v)} />
          {/each}
          <p class="text-xs text-ink-muted">All five need a name before the video can be made.</p>
        </div>
      {/if}
    </Group>

    <Group title="How much" testid="prayers-range-group">
      <Setting path="prayers.opening" label="Start at the crucifix" kind="toggle" help="Off goes straight to the first decade." />
      <Setting path="prayers.firstDecade" label="First decade" kind="number" min={1} max={5} slider={false} />
      <Setting path="prayers.lastDecade" label="Last decade" kind="number" min={1} max={5} slider={false} />
      <Setting path="prayers.closing" label="End with the closing prayers" kind="toggle" help="The Hail, Holy Queen and the final Sign of the Cross." />
    </Group>

    <Group title="Optional prayers" testid="prayers-optional-group">
      <Setting path="prayers.fatima" label="O My Jesus" kind="toggle" help="Optional. Many people add it after each Glory Be." />
      <Setting path="prayers.closingPrayer" label="Closing Prayer" kind="toggle" help="Optional. Said after the Hail, Holy Queen." />
      <Setting path="prayers.gloryBe" label="Where the Glory Be goes" kind="select" options={[["chain", "On the chain (no bead)"], ["next-bead", "On the next big bead"]]} />
    </Group>
  {:else if devotion === "jesus-prayer"}
    <Group title="On the rope" testid="prayers-rope-group" note="The Jesus Prayer is said once on each of the 33 knots.">
      <Setting path="prayers.opening" label="Start with the Sign of the Cross" kind="toggle" help="Said on the cross, before the first knot." />
      <Setting path="prayers.closing" label="End with Amen" kind="toggle" help="Said back at the cross, after the last knot. Turn on the bell for the closing to ring it first." />
    </Group>
  {:else if devotion === "theotokos-rule"}
    <Group
      title="The Rule of the Theotokos"
      testid="prayers-rule-group"
      note="“O Theotokos and Virgin, rejoice” ten times on the small beads, then each decade's remembrance and petition on the big bead. It starts and ends on the medal."
    >
      <div class="flex items-center justify-between gap-3 py-2">
        <span class="text-sm text-ink">Which fifty</span>
        <Select
          value={String(prayers.ruleDay ?? 1)}
          options={[
            ["1", "Day 1: decades 1 to 5"],
            ["2", "Day 2: decades 6 to 10"],
            ["3", "Day 3: decades 11 to 15"],
            ["0", "All 150, three times round"],
          ]}
          testid="prayers-rule-day-select"
          onchange={(v) => editor.setFor("prayers.ruleDay", null, Number(v))}
        />
      </div>
      <Setting path="prayers.opening" label="Start with the Our Father and “The door of compassion”" kind="toggle" />
      <Setting path="prayers.closing" label="End with “The door of compassion”" kind="toggle" />
    </Group>
  {:else if chaplet}
    <Group
      title="What is said on each bead"
      testid="prayers-chaplet-group"
      note="Your own prayers on the rosary's 59 beads, prayed to God alone if you wish. It starts with the Sign of the Cross and the Creed on the crucifix. It is not the Rosary itself."
    >
      {#each BEADS as [where, label, usual] (where)}
        {@const kind = beadKind(where, usual)}
        <div class="space-y-2 border-b border-edge py-3" data-testid="prayers-chaplet-{where}">
          <div class="flex items-center justify-between gap-3">
            <span class="text-sm text-ink">{label}</span>
            <Select value={kind} options={beadKinds(where)} testid="prayers-chaplet-{where}-select" onchange={(v) => setBeadKind(where, usual, v)} />
          </div>
          {#if kind === "own"}
            <TextInput value={beadPrayer(where).title ?? ""} placeholder="Title" testid="prayers-chaplet-{where}-title-input" onchange={(v) => changeBead(where, { title: v })} />
            <LinesInput lines={beadPrayer(where).lines ?? []} rows={4} placeholder="The words, one line each" testid="prayers-chaplet-{where}-lines-input" onchange={(lines) => changeBead(where, { lines })} />
          {/if}
        </div>
      {/each}
    </Group>

    <Group title="What each decade is for" testid="prayers-decades-group" note="Optional. A name is shown in the loop and said aloud before the decade. “From” is where its reading is taken from, like John 14:26.">
      {#each decadeNames as name, i (i)}
        <div class="flex gap-2 py-1.5">
          <TextInput value={name} placeholder="Decade {i + 1}" testid="prayers-decade-name-input" onchange={(v) => setDecade("items", i, v)} />
          <TextInput value={decadeFrom[i]} placeholder="From" testid="prayers-decade-from-input" onchange={(v) => setDecade("references", i, v)} />
        </div>
      {/each}
    </Group>

    <Group title="How much" testid="prayers-range-group">
      <Setting path="prayers.opening" label="Start at the crucifix" kind="toggle" help="Off goes straight to the first decade." />
      <Setting path="prayers.firstDecade" label="First decade" kind="number" min={1} max={5} slider={false} />
      <Setting path="prayers.lastDecade" label="Last decade" kind="number" min={1} max={5} slider={false} />
      <Setting path="prayers.closing" label="End at the crucifix" kind="toggle" help="Your extra prayers on the medal, then the final Sign of the Cross." />
    </Group>
  {:else}
    <Group title="Your prayers, in order" testid="prayers-own-group" note="Each one is your own words, a prayer the tool knows, or a time of silence. Give a part a name to start a new part: each part can have its own picture, voice and pace.">
      {#each own as item, i (i)}
        {@const kind = kindOf(item)}
        <div class="space-y-2 border-b border-edge py-3" data-testid="prayers-own-item">
          <div class="flex items-center gap-2">
            <span class="w-6 shrink-0 text-sm text-ink-muted">{i + 1}.</span>
            <Select value={kind} options={kinds} testid="prayers-own-kind-select" onchange={(v) => setKind(i, v)} />
            <Button variant="ghost" title="Move up" testid="prayers-own-up-btn" onclick={() => moveOwn(i, -1)}><ArrowUp size={16} /></Button>
            <Button variant="ghost" title="Move down" testid="prayers-own-down-btn" onclick={() => moveOwn(i, 1)}><ArrowDown size={16} /></Button>
            <Button variant="ghost" title="Remove this prayer" testid="prayers-own-remove-btn" onclick={() => setOwn(own.filter((_, j) => j !== i))}><Trash2 size={16} /></Button>
          </div>
          <TextInput value={item.part ?? ""} placeholder={i === 0 ? "Name of the first part" : "Starts a new part, with this name"} testid="prayers-own-part-input" onchange={(v) => changeOwn(i, { part: v })} />
          {#if kind !== "silence"}
            <TextInput value={item.title ?? ""} placeholder={kind === "own" ? "Title" : "Title (leave empty for the usual one)"} testid="prayers-own-title-input" onchange={(v) => changeOwn(i, { title: v })} />
            {#if kind === "own"}
              <LinesInput lines={item.lines ?? []} rows={4} placeholder="The words, one line each" testid="prayers-own-lines-input" onchange={(lines) => changeOwn(i, { lines })} />
            {/if}
            <TextInput value={item.say ?? ""} placeholder="Said aloud first, not shown, like “James, chapter one, verse five.”" testid="prayers-own-say-input" onchange={(v) => changeOwn(i, { say: v })} />
            <div class="flex items-center justify-between gap-3">
              <span class="text-sm text-ink">How many times</span>
              <NumberInput value={item.times ?? 1} min={1} max={100} slider={false} testid="prayers-own-times-input" onchange={(v) => changeOwn(i, { times: v })} />
            </div>
            <div class="flex items-center justify-between gap-3">
              <span class="text-sm text-ink">One line at a time, with the quiet after each</span>
              <Toggle checked={!!item.lineByLine} label="One line at a time" testid="prayers-own-linebyline-toggle" onchange={(v) => changeOwn(i, { lineByLine: v })} />
            </div>
          {/if}
          <div class="flex items-center justify-between gap-3">
            <span class="text-sm text-ink">{kind === "silence" ? "Seconds of silence" : "Seconds of quiet after it"}</span>
            <NumberInput value={item.silence ?? 0} min={0} max={600} step={1} slider={false} unit="sec" testid="prayers-own-silence-input" onchange={(v) => changeOwn(i, { silence: v })} />
          </div>
        </div>
      {/each}
      <div class="py-2">
        <Button size="sm" testid="prayers-own-add-btn" onclick={() => setOwn([...own, { title: "My prayer", lines: [] }])}><Plus size={14} /> Add a prayer</Button>
      </div>
    </Group>
  {/if}

  <Group title="Your own wording" folded testid="prayers-wording-group" note="The traditional wording is used unless you change it here. One line of the prayer on each line.">
    <div class="space-y-2 py-2">
      <Select value={wordingKey} options={(options.value?.prayers ?? []).map((p) => [p.key, p.title + (prayers.wording?.[p.key] ? " (changed)" : "")])} testid="prayers-wording-select" onchange={(v) => (wordingKey = v)} />
      <LinesInput lines={ownWording ?? builtIn} rows={9} testid="prayers-wording-input" onchange={setWording} />
      {#if ownWording}
        <Button size="sm" testid="prayers-wording-reset-btn" onclick={() => editor.resetFor(`prayers.wording.${wordingKey}`, null)}>Use the traditional wording</Button>
      {/if}
    </div>
  </Group>

  {#if rosary || chaplet}
    <Group title={chaplet ? "A reading before each decade" : "A reading before each mystery"} folded testid="prayers-readings-group" note="You supply the text, word for word. {chaplet ? 'A decade' : 'A mystery'} with no text gets no reading.">
      <Setting path="prayers.readingTitle" label="Heading over each reading" kind="text" placeholder="A Reading" help="Say “The Gospel Scene” when you describe the scene instead of quoting it." />
      {#each [1, 2, 3, 4, 5] as n (n)}
        <div class="py-2">
          {#if chaplet}
            <p class="mb-1.5 text-sm font-medium text-ink">Decade {n}{decadeNames[n - 1] ? `: ${decadeNames[n - 1]}` : ""}</p>
            {#if decadeFrom[n - 1]}<p class="mb-1.5 text-xs text-ink-muted">{decadeFrom[n - 1]}</p>{/if}
          {:else}
            <p class="mb-1.5 text-sm font-medium text-ink">Mystery {n}{setItems[n - 1] ? `: ${setItems[n - 1].name}` : ""}</p>
            {#if setItems[n - 1]?.reference}<p class="mb-1.5 text-xs text-ink-muted">{setItems[n - 1].reference}</p>{/if}
          {/if}
          <LinesInput
            lines={(prayers.readings?.[String(n)] ?? "").split("\n")}
            rows={3}
            placeholder="Paste the reading here"
            testid="prayers-reading-input"
            onchange={(lines) => (lines.length ? editor.setFor(`prayers.readings.${n}`, null, lines.join("\n")) : editor.resetFor(`prayers.readings.${n}`, null))}
          />
        </div>
      {/each}
    </Group>

    {#each EXTRAS as [where, title, note] (where)}
      <Group {title} folded {note} testid="prayers-{where}-group">
        {#each extras(where) as extra, i (i)}
          <div class="space-y-2 py-2" data-testid="prayers-{where}-item">
            <div class="flex gap-2">
              <TextInput value={extra.title} placeholder="Title" testid="prayers-extra-title-input" onchange={(v) => setExtras(where, extras(where).map((e, j) => (j === i ? { ...e, title: v } : e)))} />
              <Button variant="ghost" title="Remove this prayer" testid="prayers-extra-remove-btn" onclick={() => setExtras(where, extras(where).filter((_, j) => j !== i))}><Trash2 size={16} /></Button>
            </div>
            <LinesInput lines={extra.lines} rows={4} placeholder="The words, one line each" testid="prayers-extra-lines-input" onchange={(lines) => setExtras(where, extras(where).map((e, j) => (j === i ? { ...e, lines } : e)))} />
          </div>
        {/each}
        <div class="py-2">
          <Button size="sm" testid="prayers-{where}-add-btn" onclick={() => setExtras(where, [...extras(where), { title: "My prayer", lines: [] }])}><Plus size={14} /> Add a prayer</Button>
        </div>
      </Group>
    {/each}
  {/if}
</div>
