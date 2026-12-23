import { product } from '@repo/sample-service-contract';

export interface Mail {
  to: string;
  subject: string;
  text: string;
}

/** Sends mail, whoever carries it. */
export interface Mailer {
  send(mail: Mail): Promise<void>;
}

const mail = (to: string, subject: string, ...paragraphs: string[]): Mail => ({
  to,
  subject,
  text: `${paragraphs.join('\n\n')}\n`,
});

/** The texts of the mails about accounts. */
export const mails = {
  confirm: (to: string, url: string) =>
    mail(
      to,
      'Confirm your e-mail address',
      `Welcome to ${product.name}.`,
      `Open this link to confirm that this is your address:\n${url}`,
      'If you did not create an account, ignore this message.',
    ),
  resetPassword: (to: string, url: string) =>
    mail(
      to,
      'Choose a new password',
      `Somebody, hopefully you, asked for a new password for ${product.name}.`,
      `Open this link within an hour to choose one:\n${url}`,
      'If it was not you, ignore this message. Your password stays as it is.',
    ),
  signUpAgain: (to: string, webOrigin: string) =>
    mail(
      to,
      'You already have an account',
      `Somebody, hopefully you, tried to create an account for ${product.name} with this address, which has one already.`,
      `Sign in, or choose a new password, here:\n${webOrigin}/sign-in`,
      'If it was not you, ignore this message.',
    ),
};
