<script>
import { enhance } from "$app/forms";

/** @type {{ record?: { title?: string, artist?: string, discogs_uri?: string }, form?: any }} */
let { record, form } = $props();

const isEditing = $derived(Boolean(record));
</script>

<form method="POST" use:enhance class="mx-auto flex max-w-md flex-col gap-4">
  <label class="flex flex-col gap-1">
    <span>Title</span>
    <input
      name="title"
      type="text"
      required
      value={form?.data?.title ?? record?.title ?? ''}
      class="border px-3 py-2"
    />
  </label>

  <label class="flex flex-col gap-1">
    <span>Artist</span>
    <input
      name="artist"
      type="text"
      required
      value={form?.data?.artist ?? record?.artist ?? ''}
      class="border px-3 py-2"
    />
  </label>

  <label class="flex flex-col gap-1">
    <span>Discogs URI</span>
    <input
      name="discogs_uri"
      type="text"
      value={form?.data?.discogs_uri ?? record?.discogs_uri ?? ''}
      class="border px-3 py-2"
    />
  </label>

  {#if form?.error}
    <p class="text-sm text-red-600">{form.error}</p>
  {/if}

  <div class="flex items-center justify-end gap-4 pt-2">
    <a href="/">Cancel</a>
    <button type="submit" class="border px-4 py-2">
      {isEditing ? 'Save Changes' : 'Add Record'}
    </button>
  </div>
</form>
