"use client";

import { useState, useEffect, useCallback } from "react";
import { fetchGossipFeed } from "../api";
import { GossipMessage } from "../types";
import { DEFAULT_POLL_INTERVAL } from "@/core/config/constants";

export function useGossipFeed() {
  const [messages, setMessages] = useState<GossipMessage[]>([]);
  const [isLoading, setIsLoading] = useState<boolean>(true);

  const load = useCallback(async () => {
    try {
      const data = await fetchGossipFeed();
      setMessages(data);
    } catch {
      // silent — server may be starting
    } finally {
      setIsLoading(false);
    }
  }, []);

  useEffect(() => {
    load();
    const id = setInterval(load, DEFAULT_POLL_INTERVAL);
    return () => clearInterval(id);
  }, [load]);

  return { messages, isLoading };
}
