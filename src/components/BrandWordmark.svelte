<!-- CSS mask-image でテーマ色に適応し余白をトリミングするブランドロゴテキスト -->
<script lang="ts">
  const logoUrl = `${import.meta.env.BASE_URL}Machirun_Explorer.svg`;

  let {
    height = "1.35rem",
    label = "Machirun Explorer",
  }: {
    height?: string;
    label?: string;
  } = $props();
</script>

<span
  class="brand-wordmark"
  role="img"
  aria-label={label}
  style={`--wordmark-height: ${height}; --wordmark-mask-url: url("${logoUrl}");`}
>
  <span class="wordmark-glyph" aria-hidden="true"></span>
</span>

<style>
  .brand-wordmark {
    --wordmark-color: #80801f;
    aspect-ratio: 1396 / 192;
    block-size: var(--wordmark-height, 1.35rem);
    display: inline-block;
    flex-shrink: 0;
    inline-size: auto;
    max-inline-size: 100%;
    overflow: hidden;
    position: relative;
    vertical-align: middle;
  }

  :global(body.dark) .brand-wordmark {
    --wordmark-color: var(--primary, #d4d47a);
  }

  .wordmark-glyph {
    background-color: var(--wordmark-color);
    block-size: 260.4167%;
    display: block;
    inline-size: 107.4499%;
    inset-block-start: -80.2083%;
    inset-inline-start: -3.7249%;
    -webkit-mask-image: var(--wordmark-mask-url);
    mask-image: var(--wordmark-mask-url);
    -webkit-mask-position: center;
    mask-position: center;
    -webkit-mask-repeat: no-repeat;
    mask-repeat: no-repeat;
    -webkit-mask-size: 100% 100%;
    mask-size: 100% 100%;
    position: absolute;
  }
</style>
