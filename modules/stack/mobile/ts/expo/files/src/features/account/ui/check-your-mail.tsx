import { View } from 'react-native';
import { Button } from '../../../components/button.tsx';
import { Notice } from '../../../components/notice.tsx';

interface CheckYourMailProps {
  address: string;
  onDone: () => void;
}

/** The same words whether the address has an account or not: nobody learns it here. */
export const CheckYourMail = ({ address, onDone }: CheckYourMailProps) => (
  <View className="gap-6">
    <Notice
      look="success"
      title="Look into your mail"
      description={`We have sent a message to ${address}. Open the link in it, and come back here.`}
    />
    <Button label="Back to the sign-in" look="plain" onPress={onDone} />
  </View>
);
