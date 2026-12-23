import { NewProject } from '@repo/sample-service-contract';
import { useMutation } from '@tanstack/react-query';
import { Form, useAppForm, whenSent } from '../../../components/form.tsx';
import { startProject } from '../application/projects.ts';
import { useProjects } from './projects.ts';

export function NewProjectForm() {
  const attempt = useMutation(startProject(useProjects()));
  const form = useAppForm({
    defaultValues: { name: '' },
    validationLogic: whenSent,
    validators: { onDynamic: NewProject },
    onSubmit: ({ value }) =>
      attempt.mutateAsync(value).then(
        () => form.reset(),
        () => undefined,
      ),
  });
  return (
    <Form form={form} error={attempt.error}>
      <form.AppField name="name">{(field) => <field.TextField label="Name of the project" />}</form.AppField>
      <form.SubmitButton label="Start the project" />
    </Form>
  );
}
