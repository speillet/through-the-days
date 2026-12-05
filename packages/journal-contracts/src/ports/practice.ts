import type { CbtApi } from '../cbt-types';
import type { GuidedApi } from '../guided-types';
import type { CbtPracticeApi } from '../practice-types';

export interface PracticePort extends CbtApi, CbtPracticeApi, GuidedApi {}
