import { NewTask } from '@repo/sample-service-contract';
import { useMutation } from '@tanstack/react-query';
import { Form, useAppForm, whenSent } from '../../components/form.tsx';
import { planTask } from './tasks.ts';

export function NewTaskForm({ projectId }: { projectId: string }) {
  const attempt = useMutation(planTask(projectId));
  const form = useAppForm({
    defaultValues: { title: '' },
    validationLogic: whenSent,
    validators: { onDynamic: NewTask },
    onSubmit: ({ value }) =>
      attempt.mutateAsync(value).then(
        () => form.reset(),
        () => undefined,
      ),
  });
  return (
    <Form form={form} label="New task" error={attempt.error}>
      <form.AppField name="title">{(field) => <field.TextField label="What is to do?" />}</form.AppField>
      <form.SubmitButton label="Add the task" />
    </Form>
  );
}
