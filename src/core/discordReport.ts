/**
 * Discord 貼り付け用 Markdown テキスト整形・コピーモジュール。
 *
 * **座標非記載原則**: 入力型 [`DiscordReportInput`] は空間座標および `world_id` を持たず、 出力 Markdown
 * テキストは常に Discord の 2,000 文字上限以内に安全に収める。
 */

import type { DiscordReportInput } from "./types.ts";

/** Discord 通常メッセージの最大文字数上限 */
export const DISCORD_MAX_CHARS = 2000;

/** 省略時に所見本文末尾へ付与する案内文字列 */
const TRUNCATION_SUFFIX = "…（文字数制限により省略）";

function resolvePoseStatusLabel(
  poseStatus: DiscordReportInput["poseStatus"],
): string {
  if (poseStatus === "cached") {
    return "撮影時点座標: キャッシュあり（非記載）";
  }
  if (poseStatus === "not_found") {
    return "撮影時点座標: 未取得";
  }
  return "";
}

/**
 * 報告書の各項目から Discord 貼り付け用の整形済み Markdown テキストを生成する。
 *
 * - 座標および `world_id` は一切含めない。
 * - 全体が [`DISCORD_MAX_CHARS`]（2,000 文字）を超える場合は所見本文を安全に切り詰める。
 *
 * @param input 報告書テキスト生成入力（座標非含有）
 * @returns Discord にそのまま貼り付け可能な Markdown 文字列
 */
export function formatDiscordReport(input: DiscordReportInput): string {
  const docTitle = input.documentTitle?.trim() || "現地調査報告書";
  const orgName = input.organizationName?.trim() ?? "";
  const heading = orgName ? `## ${orgName} — ${docTitle}` : `## ${docTitle}`;

  const docNumber = input.documentNumber.trim() || "-";
  const reportDate = input.reportDate.trim() || "-";
  const title = input.title.trim() || "（件名未入力）";
  const reporter = input.reporter.trim() || "-";
  const area = input.area.trim() || "-";
  const photoName = input.sourcePhotoName?.trim() || "";
  const poseLabel = resolvePoseStatusLabel(input.poseStatus);

  const metaLines = [
    `**文書番号**: ${escapeLine(docNumber)}`,
    `**報告日**: ${escapeLine(reportDate)}`,
    `**件名**: ${escapeLine(title)}`,
    `**報告者**: ${escapeLine(reporter)}`,
    `**対象地区・区分**: ${escapeLine(area)}`,
  ];
  if (photoName) {
    metaLines.push(`**参考写真**: \`${photoName.replaceAll("`", "")}\``);
  }
  if (poseLabel) {
    metaLines.push(`**状態**: ${poseLabel}`);
  }

  const headerBlock = `${heading}\n${metaLines.join("\n")}\n\n### 所見・報告内容\n`;
  const rawSummary = input.summary.trim() || "（所見・報告事項の記載なし）";

  const fullText = `${headerBlock}${rawSummary}`;
  if (Array.from(fullText).length <= DISCORD_MAX_CHARS) {
    return fullText;
  }

  const headerLen = Array.from(headerBlock).length;
  const suffixLen = Array.from(TRUNCATION_SUFFIX).length;
  const available = DISCORD_MAX_CHARS - headerLen - suffixLen;
  if (available <= 0) {
    return (
      sliceChars(headerBlock, DISCORD_MAX_CHARS - suffixLen) + TRUNCATION_SUFFIX
    );
  }

  const truncatedSummary = sliceChars(rawSummary, available).trimEnd();
  return `${headerBlock}${truncatedSummary}${TRUNCATION_SUFFIX}`;
}

/**
 * 整形済み Markdown テキストをクリップボードへコピーする
 *
 * @param text コピー対象テキスト
 * @returns コピー成功時は `true`、利用不可・失敗時は `false`
 */
export async function copyDiscordReport(text: string): Promise<boolean> {
  if (
    typeof navigator === "undefined" ||
    !navigator.clipboard ||
    typeof navigator.clipboard.writeText !== "function"
  ) {
    return false;
  }
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
}

/**
 * Discord テキストの文字数をコードポイント基準で数える
 *
 * @param text 対象文字列
 */
export function countDiscordChars(text: string): number {
  return Array.from(text).length;
}

function escapeLine(value: string): string {
  return value.replace(/[\r\n]+/g, " ").trim();
}

function sliceChars(value: string, maxChars: number): string {
  if (maxChars <= 0) return "";
  return Array.from(value).slice(0, maxChars).join("");
}
