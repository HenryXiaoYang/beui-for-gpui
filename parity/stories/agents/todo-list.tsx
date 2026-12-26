// The preview, and under it a list whose tasks come and go, for the states a run doesn't reach.
import { useState } from "react";
import { type TodoItem, TodoList } from "@/components/agents/todo-list";
import { TodoListPreview } from "@/components/previews/agents/todo-list.preview";

const read: TodoItem = { id: "read", title: "Read the code", status: "completed" };
const write: TodoItem = { id: "write", title: "Write the fix", status: "in-progress" };
const ask: TodoItem = { id: "ask", title: "Ask for a review", status: "cancelled", detail: "skipped" };
const more: TodoItem[] = ["Update the docs of every component that changed, and also those that link to them", "Run the tests", "Tag a release"].map((title, i) => ({ id: `more-${i}`, title }));
const STATES: TodoItem[][] = [
  [read, write, ask],
  [read, ask, more[0]],
  [read, ask, ...more],
  [],
  [read],
  [read, write, ask],
];

export default function Story() {
  const [state, setState] = useState(0);
  return (
    <div className="flex w-full flex-col items-center gap-3">
      <TodoListPreview />
      <div className="w-full max-w-lg" style={{ height: 230 }}>
        <TodoList items={STATES[state]} maxHeight={134} />
      </div>
      <button type="button" style={{ width: 60, height: 20 }} aria-label="Next" onClick={() => setState((state + 1) % STATES.length)} />
    </div>
  );
}
