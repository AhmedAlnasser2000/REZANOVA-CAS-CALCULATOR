export declare const DURATIONS: Readonly<Record<string, number>>;
export declare function assignShards(
  paths: readonly string[],
  durations: Readonly<Record<string, number>>,
  count: number,
): { files: string[]; weight: number }[];
