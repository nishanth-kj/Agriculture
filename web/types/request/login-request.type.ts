/** Login request: `identifier` is an email address or a username. */
export type LoginPayload = {
    identifier: string;
    password: string;
}
