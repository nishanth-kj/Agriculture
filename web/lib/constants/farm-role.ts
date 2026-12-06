import { EnumItem } from '@/lib/enum/enum-item.type';

/** Farm role (`farm_memberships.farm_role`). Mirrors api/src/constants/farm_role.rs. */
export const FARM_ROLE = {
    FARM_OWNER: new EnumItem(1, 'Farm Owner'),
    FARM_MANAGER: new EnumItem(2, 'Farm Manager'),
    FIELD_WORKER: new EnumItem(3, 'Field Worker'),
    AGRONOMIST: new EnumItem(4, 'Agronomist'),
} as const;
