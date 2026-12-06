<script>
  import RecordForm from '#lib/RecordForm.svelte';
  let { data, form } = $props();
</script>

<RecordForm record={data.record} {form} />
