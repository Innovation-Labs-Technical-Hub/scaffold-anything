import { Banner } from '@astryxdesign/core/Banner';

/** The same words whether the address has an account or not: nobody learns it here. */
export const CheckYourMail = ({ address }: { address: string }) => (
  <Banner
    status="success"
    title="Look into your mail"
    description={`We have sent a message to ${address}. Open the link in it to go on.`}
  />
);
