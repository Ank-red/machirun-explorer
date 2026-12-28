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
    position: relative;
    display: inline-block;
    flex-shrink: 0;
    aspect-ratio: 1396 / 192;
    inline-size: auto;
    max-inline-size: 100%;
    block-size: var(--wordmark-height, 1.35rem);
    overflow: hidden;
    vertical-align: middle;
  }

  :global(body.dark) .brand-wordmark {
    --wordmark-color: var(--primary, #d4d47a);
  }

  .wordmark-glyph {
    position: absolute;
    inset-block-start: -80.2083%;
    inset-inline-start: -3.7249%;
    display: block;
    inline-size: 107.4499%;
    block-size: 260.4167%;
    background-color: var(--wordmark-color);
    -webkit-mask-image: var(--wordmark-mask-url);
    mask-image: var(--wordmark-mask-url);
    -webkit-mask-repeat: no-repeat;
    mask-repeat: no-repeat;
    -webkit-mask-position: center;
    mask-position: center;
    -webkit-mask-size: 100% 100%;
    mask-size: 100% 100%;
  }
</style>
