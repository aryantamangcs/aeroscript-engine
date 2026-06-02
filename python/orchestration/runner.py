from dataclasses import dataclass
from typing import Dict, Optional


@dataclass
class NodeProcess:
    node_id: str
    address: str
    process_id: Optional[int] = None


class Orchestrator:
    def __init__(self) -> None:
        self._nodes: Dict[str, NodeProcess] = {}

    def start_node(self, node_id: str, address: str) -> NodeProcess:
        raise NotImplementedError("Process spawning not wired yet")

    def stop_node(self, node_id: str) -> None:
        raise NotImplementedError("Process shutdown not wired yet")

    def nodes(self) -> Dict[str, NodeProcess]:
        return dict(self._nodes)
