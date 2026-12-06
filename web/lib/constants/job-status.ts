import { EnumItem } from '@/lib/enum/enum-item.type';

/** Job status (`jobs.job_status`). Mirrors api/src/constants/job_status.rs. */
export const JOB_STATUS = {
    PENDING: new EnumItem(1, 'Pending'),
    RUNNING: new EnumItem(2, 'Running'),
    COMPLETED: new EnumItem(3, 'Completed'),
    FAILED: new EnumItem(4, 'Failed'),
    DEAD: new EnumItem(5, 'Dead'),
    CANCELLED: new EnumItem(6, 'Cancelled'),
} as const;
