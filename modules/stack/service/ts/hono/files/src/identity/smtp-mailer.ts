import { createTransport } from 'nodemailer';
import type { Mailer } from './mail.ts';

export function smtpMailer({ SMTP_URL, MAIL_FROM }: { SMTP_URL: string; MAIL_FROM: string }): Mailer {
  const transport = createTransport(SMTP_URL);
  return {
    async send(mail) {
      await transport.sendMail({ from: MAIL_FROM, ...mail });
    },
  };
}
