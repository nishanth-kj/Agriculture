import { EnumItem } from '@/lib/enum/enum-item.type';

/** Job type (`jobs.job_type`, `schedules.job_type`). Mirrors api/src/constants/job_type.rs. */
export const JOB_TYPE = {
    SOIL_FERTILITY: new EnumItem(1, 'Soil Fertility'),
    CROP_RECOMMENDATION: new EnumItem(2, 'Crop Recommendation'),
    CROP_YIELD: new EnumItem(3, 'Crop Yield'),
    PEST_DIAGNOSIS: new EnumItem(4, 'Pest Diagnosis'),
    ASSISTANT_CHAT: new EnumItem(5, 'Assistant Chat'),
    REMINDER: new EnumItem(6, 'Reminder'),
} as const;
