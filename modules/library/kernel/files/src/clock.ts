/** The time, passed in, so that a rule that depends on it can be tested. */
export type Clock = () => Date;

export const systemClock: Clock = () => new Date();
