import type {
  BinomialState,
  CorrelationState,
  FrequencyTable,
  MeanInferenceState,
  NormalState,
  PoissonState,
  RegressionState,
  StatisticsScreen,
  StatisticsDataSummaryState,
  StatisticsWorkingSource,
  StatsDataset,
} from '../../types/calculator';
import {
  DEFAULT_STATS_DATASET,
  DEFAULT_FREQUENCY_TABLE,
  DEFAULT_STATISTICS_DATA_SUMMARY_STATE,
  DEFAULT_BINOMIAL_STATE,
  DEFAULT_NORMAL_STATE,
  DEFAULT_POISSON_STATE,
  DEFAULT_MEAN_INFERENCE_STATE,
  DEFAULT_REGRESSION_STATE,
  DEFAULT_CORRELATION_STATE,
} from './defaults';
export {
  DEFAULT_STATS_DATASET,
  DEFAULT_FREQUENCY_TABLE,
  DEFAULT_STATISTICS_DATA_SUMMARY_STATE,
  DEFAULT_BINOMIAL_STATE,
  DEFAULT_NORMAL_STATE,
  DEFAULT_POISSON_STATE,
  DEFAULT_MEAN_INFERENCE_STATE,
  DEFAULT_REGRESSION_STATE,
  DEFAULT_CORRELATION_STATE,
  DEFAULT_STATISTICS_RELATIONSHIPS_STATE,
} from './defaults';
import { buildStatisticsStructuredDraft, serializeStatisticsRequest } from './serializer';

export function buildStatisticsInputLatex(
  screen: StatisticsScreen,
  state: {
    dataset: StatsDataset;
    frequencyTable: FrequencyTable;
    dataSummary: StatisticsDataSummaryState;
    binomial: BinomialState;
    normal: NormalState;
    poisson: PoissonState;
    meanInference: MeanInferenceState;
    regression: RegressionState;
    correlation: CorrelationState;
  },
  workingSource: StatisticsWorkingSource = 'dataset',
) {
  return buildStatisticsStructuredDraft(screen, state, workingSource);
}

export function defaultStatisticsDraftForScreen(
  screen: StatisticsScreen,
  workingSource: StatisticsWorkingSource = screen === 'frequency' ? 'frequencyTable' : 'dataset',
) {
  switch (screen) {
    case 'home':
    case 'probabilityHome':
    case 'inferenceHome':
      return '';
    case 'dataEntry':
      return serializeStatisticsRequest({
        kind: 'dataset',
        values: DEFAULT_STATS_DATASET.values,
      });
    case 'descriptive':
      return workingSource === 'frequencyTable'
        ? serializeStatisticsRequest({
            kind: 'descriptive',
            source: 'frequencyTable',
            rows: DEFAULT_FREQUENCY_TABLE.rows,
            quartiles: DEFAULT_STATISTICS_DATA_SUMMARY_STATE.quartiles,
            context: DEFAULT_STATISTICS_DATA_SUMMARY_STATE.context,
          })
        : serializeStatisticsRequest({
            kind: 'descriptive',
            source: 'dataset',
            values: DEFAULT_STATS_DATASET.values,
            quartiles: DEFAULT_STATISTICS_DATA_SUMMARY_STATE.quartiles,
            context: DEFAULT_STATISTICS_DATA_SUMMARY_STATE.context,
          });
    case 'frequency':
      return workingSource === 'frequencyTable'
        ? serializeStatisticsRequest({
            kind: 'frequency',
            source: 'frequencyTable',
            rows: DEFAULT_FREQUENCY_TABLE.rows,
          })
        : serializeStatisticsRequest({
            kind: 'frequency',
            source: 'dataset',
            values: DEFAULT_STATS_DATASET.values,
          });
    case 'meanInference':
      return workingSource === 'frequencyTable'
        ? serializeStatisticsRequest({
            kind: 'meanInference',
            source: 'frequencyTable',
            rows: DEFAULT_FREQUENCY_TABLE.rows,
            mode: DEFAULT_MEAN_INFERENCE_STATE.mode,
            level: DEFAULT_MEAN_INFERENCE_STATE.level,
          })
        : serializeStatisticsRequest({
            kind: 'meanInference',
            source: 'dataset',
            values: DEFAULT_STATS_DATASET.values,
            mode: DEFAULT_MEAN_INFERENCE_STATE.mode,
            level: DEFAULT_MEAN_INFERENCE_STATE.level,
          });
    default:
      return buildStatisticsStructuredDraft(
        screen,
        {
          dataset: DEFAULT_STATS_DATASET,
          frequencyTable: DEFAULT_FREQUENCY_TABLE,
          dataSummary: DEFAULT_STATISTICS_DATA_SUMMARY_STATE,
          binomial: DEFAULT_BINOMIAL_STATE,
          normal: DEFAULT_NORMAL_STATE,
          poisson: DEFAULT_POISSON_STATE,
          meanInference: DEFAULT_MEAN_INFERENCE_STATE,
          regression: DEFAULT_REGRESSION_STATE,
          correlation: DEFAULT_CORRELATION_STATE,
        },
        workingSource,
      );
  }
}
