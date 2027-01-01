<!--
  Copyright (c) 2026 Andrea Re - info@digitare.net
  Autore: Andrea Re @ 2026 - info@digitare.net

  Novità delle versioni successive a quella in uso, dal registro delle modifiche.
-->
<script lang="ts">
  import type { Novita } from "../lib/api";

  let { novita }: { novita: Novita[] } = $props();
</script>

{#if novita.length > 0}
  <!-- Elenco scorrevole: raggiungibile con Tab per scorrerlo da tastiera. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="novita" role="region" aria-label="Novità delle nuove versioni" tabindex="0">
    {#each novita as v (v.versione)}
      <h3 class="h6 mb-1">Versione {v.versione}</h3>
      {#each v.gruppi as g, i (i)}
        {#if g.titolo}<p class="gruppo mb-0">{g.titolo}</p>{/if}
        <ul>
          {#each g.voci as voce, j (j)}
            <li>{voce}</li>
          {/each}
        </ul>
      {/each}
    {/each}
  </div>
{/if}

<style>
  .novita {
    max-height: 16rem;
    overflow-y: auto;
    border: 1px solid var(--ri-bordo, #d9dadb);
    border-radius: 4px;
    padding: 0.75rem 1rem 0.25rem;
    margin-bottom: 0.75rem;
  }
  .gruppo {
    font-weight: 600;
    font-size: 0.875rem;
  }
  ul {
    margin-bottom: 0.5rem;
    padding-left: 1.25rem;
  }
  li {
    font-size: 0.875rem;
  }
</style>
