/** Plain starting values of this locked workspace, kept apart from its serializer so startup never loads it (W0-PREP). */
import type {
  BinomialState,
  CorrelationState,
  FrequencyTable,
  MeanInferenceState,
  NormalState,
  PoissonState,
  RegressionState,
  StatisticsDataSummaryState,
  StatisticsRelationshipsState,
  StatsDataset,
} from '../../types/calculator';

export const DEFAULT_STATS_DATASET: StatsDataset = {
  values: ['12', '15', '15', '18', '20'],
};

export const DEFAULT_FREQUENCY_TABLE: FrequencyTable = {
  rows: [
    { value: '1', frequency: '2' },
    { value: '2', frequency: '3' },
  ],
};

export const DEFAULT_STATISTICS_DATA_SUMMARY_STATE: StatisticsDataSummaryState = {
  analysis: 'descriptive',
  quartiles: 'halves',
  context: 'compare',
};

export const DEFAULT_BINOMIAL_STATE: BinomialState = {
  n: '10',
  p: '0.5',
  x: '3',
  event: 'exactly',
  lower: '2',
  upper: '5',
  lowerBound: 'inclusive',
  upperBound: 'inclusive',
  mode: 'pmf',
};

export const DEFAULT_NORMAL_STATE: NormalState = {
  mean: '0',
  standardDeviation: '1',
  x: '1.96',
  event: 'atMost',
  lower: '-1',
  upper: '1',
  lowerBound: 'inclusive',
  upperBound: 'inclusive',
  mode: 'cdf',
};

export const DEFAULT_POISSON_STATE: PoissonState = {
  lambda: '4',
  x: '2',
  event: 'exactly',
  lower: '2',
  upper: '5',
  lowerBound: 'inclusive',
  upperBound: 'inclusive',
  mode: 'pmf',
};

export const DEFAULT_MEAN_INFERENCE_STATE: MeanInferenceState = {
  mode: 'ci',
  level: '0.95',
  mu0: '15',
  alternative: 'twoSided',
};

export const DEFAULT_REGRESSION_STATE: RegressionState = {
  points: [
    { x: '1', y: '2' },
    { x: '2', y: '4' },
    { x: '3', y: '6' },
  ],
};

export const DEFAULT_CORRELATION_STATE: CorrelationState = {
  points: [
    { x: '1', y: '2' },
    { x: '2', y: '5' },
    { x: '3', y: '7' },
  ],
};

export const DEFAULT_STATISTICS_RELATIONSHIPS_STATE: StatisticsRelationshipsState = {
  analysis: 'regression',
  points: DEFAULT_REGRESSION_STATE.points.map((point) => ({ ...point })),
};
