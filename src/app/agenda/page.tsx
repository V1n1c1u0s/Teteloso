import { SecondaryScreenPage } from "@/presentation/components/secondary-screens";

export const metadata = { title: "Agenda | teteloso", description: "Consulte os prazos das suas tarefas" };

export default function AgendaRoute() {
  return <SecondaryScreenPage screen="Agenda" />;
}
