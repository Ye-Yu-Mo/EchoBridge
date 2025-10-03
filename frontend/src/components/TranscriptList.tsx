import { useMemo } from 'react';
import type { TranscriptionSegment, TranscriptionSession } from '../types';

const formatTimestamp = (value: number) => {
  return new Date(value).toLocaleString();
};

interface TranscriptListProps {
  segments: TranscriptionSegment[];
  taskId: string | null;
  onDownload: (
    format: 'txt' | 'docx' | 'audio',
    taskId?: string
  ) => void;
  history: TranscriptionSession[];
}

export const TranscriptList = ({
  segments,
  taskId,
  onDownload,
  history,
}: TranscriptListProps) => {
  const combinedText = useMemo(() => {
    if (segments.length === 0) return '';

    // 智能合并句子
    const paragraphs: Array<{ original: string; translated: string }> = [];
    let currentOriginal = '';
    let currentTranslated = '';

    for (let i = 0; i < segments.length; i++) {
      const segment = segments[i];
      const text = segment.original.trim();

      // 如果是第一个片段，直接开始新段落
      if (i === 0) {
        currentOriginal = segment.original;
        currentTranslated = segment.translated;
        continue;
      }

      const prevText = segments[i - 1].original.trim();
      const prevEndsWithPeriod = /[.?!]\s*$/.test(prevText);
      const startsLower = /^[a-z]/.test(text);
      const wordCount = text.split(/\s+/).length;

      // 合并条件：
      // 1. 小写字母开头（明显是延续）
      // 2. 前一句没有句号结尾（句子未完成）
      // 3. 前一句有句号，但当前句很短（<8个词），可能是同一段落
      const shouldMerge =
        startsLower ||
        !prevEndsWithPeriod ||
        (prevEndsWithPeriod && wordCount < 8);

      if (shouldMerge) {
        currentOriginal += ' ' + segment.original;
        currentTranslated += ' ' + segment.translated;
      } else {
        // 保存当前段落，开始新段落
        paragraphs.push({
          original: currentOriginal,
          translated: currentTranslated,
        });
        currentOriginal = segment.original;
        currentTranslated = segment.translated;
      }
    }

    // 保存最后的段落
    if (currentOriginal) {
      paragraphs.push({
        original: currentOriginal,
        translated: currentTranslated,
      });
    }

    return paragraphs
      .map((p) => `${p.original}\n${p.translated}`)
      .join('\n');
  }, [segments]);

  return (
    <div className="w-full max-w-4xl mx-auto p-6">
      <div className="flex justify-between items-center mb-6">
        <h2 className="text-2xl font-bold text-gray-800">即時轉錄</h2>
        {taskId && segments.length > 0 && (
          <div className="flex gap-2">
            <button
              onClick={() => onDownload('txt', taskId)}
              className="px-4 py-2 bg-green-600 text-white rounded-lg
                         hover:bg-green-700 transition-colors"
            >
              下載 TXT
            </button>
            <button
              onClick={() => onDownload('docx', taskId)}
              className="px-4 py-2 bg-blue-600 text-white rounded-lg
                         hover:bg-blue-700 transition-colors"
            >
              下載 DOCX
            </button>
          </div>
        )}
      </div>

      {segments.length === 0 ? (
        <div className="text-center py-12 text-gray-500">
          <p>尚無轉錄內容。開始錄音以查看結果。</p>
        </div>
      ) : (
        <div className="bg-white rounded-lg shadow-md border border-gray-200 overflow-hidden">
          <div className="bg-gray-800 text-white px-4 py-3 font-semibold">
            轉錄內容
          </div>
          <div
            className="p-6 h-96 overflow-y-auto text-gray-800 leading-relaxed text-base whitespace-pre-line"
            style={{ fontFamily: 'system-ui, -apple-system, sans-serif' }}
          >
            {combinedText || '聆聽中...'}
          </div>
        </div>
      )}

      {history.length > 0 && (
        <div className="mt-8">
          <h3 className="text-xl font-semibold text-gray-800 mb-4">
            最近紀錄
          </h3>
          <div className="space-y-3">
              {history.map((session) => {
              const formatted = formatTimestamp(session.completedAt);
              return (
                <div
                  key={session.taskId}
                  className="flex flex-col md:flex-row md:items-center md:justify-between bg-white border border-gray-200 rounded-lg px-4 py-3 shadow-sm"
                >
                  <p className="text-sm text-gray-600 mb-2 md:mb-0">{formatted}</p>
                  <div className="flex gap-2 mt-3 md:mt-0">
                    <button
                      onClick={() => onDownload('txt', session.taskId)}
                      className="px-3 py-2 text-sm bg-green-600 text-white rounded-lg hover:bg-green-700 transition-colors"
                    >
                      下載 TXT
                    </button>
                    <button
                      onClick={() => onDownload('docx', session.taskId)}
                      className="px-3 py-2 text-sm bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors"
                    >
                      下載 DOCX
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      )}
    </div>
  );
};
