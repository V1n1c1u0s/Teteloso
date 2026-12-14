import { TasksPage } from "@/presentation/components/tasks-page";

export const metadata = {
  title: "Tarefas | teteloso",
  description: "Gerencie suas tarefas no teteloso",
};

export default function TasksRoute() {
  return <TasksPage />;
}
