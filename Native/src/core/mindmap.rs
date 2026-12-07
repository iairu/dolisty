//! The mind map kept with each task: one main node tied to the task title,
//! one node per subtask, and free nodes and links the user adds.

use super::model::{new_id, NodeConnection, NodeData, NodeLayout};

pub const NODE_W: f32 = 190.0;
pub const NODE_H: f32 = 56.0;

/// Bring a stored layout in line with the task: the main node carries the
/// title, every subtask has a node (new ones are linked to the main node),
/// and nodes of deleted subtasks go, along with links that lost an end.
pub fn sync(layout: Option<NodeLayout>, title: &str, subtasks: &[(String, String)]) -> NodeLayout {
    let mut layout = layout.unwrap_or_default();
    let main_id = match layout.nodes.iter_mut().find(|n| n.is_main) {
        Some(main) => {
            main.title = title.to_string();
            main.id.clone()
        }
        None => {
            let node = NodeData {
                id: new_id(),
                title: title.to_string(),
                x: -NODE_W / 2.0,
                y: -NODE_H / 2.0,
                width: NODE_W,
                height: NODE_H,
                is_main: true,
                ..Default::default()
            };
            let id = node.id.clone();
            layout.nodes.insert(0, node);
            id
        }
    };
    layout.nodes.retain(|n| {
        n.sub_task_id
            .as_ref()
            .is_none_or(|s| subtasks.iter().any(|(id, _)| id == s))
    });
    for (i, (id, name)) in subtasks.iter().enumerate() {
        match layout
            .nodes
            .iter_mut()
            .find(|n| n.sub_task_id.as_deref() == Some(id.as_str()))
        {
            Some(node) => node.title = name.clone(),
            None => {
                let node = NodeData {
                    id: new_id(),
                    title: name.clone(),
                    x: 170.0,
                    y: (i as f32 - (subtasks.len() as f32 - 1.0) / 2.0) * (NODE_H + 24.0)
                        - NODE_H / 2.0,
                    width: NODE_W,
                    height: NODE_H,
                    sub_task_id: Some(id.clone()),
                    ..Default::default()
                };
                layout.connections.push(NodeConnection {
                    id: new_id(),
                    from_id: main_id.clone(),
                    to_id: node.id.clone(),
                });
                layout.nodes.push(node);
            }
        }
    }
    for n in &mut layout.nodes {
        if n.width < 40.0 {
            n.width = NODE_W;
        }
        if n.height < 24.0 {
            n.height = NODE_H;
        }
    }
    let ids: Vec<String> = layout.nodes.iter().map(|n| n.id.clone()).collect();
    layout
        .connections
        .retain(|c| ids.contains(&c.from_id) && ids.contains(&c.to_id) && c.from_id != c.to_id);
    layout
}

/// Link two nodes, unless they already are (in either direction).
pub fn connect(layout: &mut NodeLayout, from: &str, to: &str) -> bool {
    if from == to
        || layout
            .connections
            .iter()
            .any(|c| (c.from_id == from && c.to_id == to) || (c.from_id == to && c.to_id == from))
    {
        return false;
    }
    layout.connections.push(NodeConnection {
        id: new_id(),
        from_id: from.to_string(),
        to_id: to.to_string(),
    });
    true
}

/// Remove a free node and its links. The main node and subtask nodes stay.
pub fn remove(layout: &mut NodeLayout, id: &str) -> bool {
    if !layout
        .nodes
        .iter()
        .any(|n| n.id == id && !n.is_main && n.sub_task_id.is_none())
    {
        return false;
    }
    layout.nodes.retain(|n| n.id != id);
    layout
        .connections
        .retain(|c| c.from_id != id && c.to_id != id);
    true
}

pub fn add_free(layout: &mut NodeLayout, x: f32, y: f32) -> String {
    let node = NodeData {
        id: new_id(),
        title: "New node".into(),
        x,
        y,
        width: NODE_W,
        height: NODE_H,
        ..Default::default()
    };
    let id = node.id.clone();
    layout.nodes.push(node);
    id
}

#[cfg(test)]
mod tests {
    use super::*;

    fn subs(names: &[&str]) -> Vec<(String, String)> {
        names
            .iter()
            .map(|n| (format!("id-{n}"), n.to_string()))
            .collect()
    }

    #[test]
    fn a_new_map_has_the_task_and_its_subtasks_linked() {
        let layout = sync(None, "Plan trip", &subs(&["Flights", "Hotel"]));
        assert_eq!(layout.nodes.len(), 3);
        assert!(layout.nodes[0].is_main);
        assert_eq!(layout.nodes[0].title, "Plan trip");
        assert_eq!(layout.connections.len(), 2);
        assert!(layout
            .connections
            .iter()
            .all(|c| c.from_id == layout.nodes[0].id));
    }

    #[test]
    fn syncing_follows_renames_and_deletions_and_keeps_positions() {
        let mut layout = sync(None, "Plan trip", &subs(&["Flights", "Hotel"]));
        layout.nodes[1].x = 999.0;
        let free = add_free(&mut layout, 10.0, 10.0);
        let hotel = layout.nodes[2].id.clone();
        assert!(connect(&mut layout, &free, &hotel));
        assert!(!connect(&mut layout, &hotel, &free), "already linked");
        let renamed = vec![("id-Flights".to_string(), "Book flights".to_string())];
        let layout = sync(Some(layout), "Plan the trip", &renamed);
        assert_eq!(layout.nodes[0].title, "Plan the trip");
        let flights = layout
            .nodes
            .iter()
            .find(|n| n.sub_task_id.is_some())
            .unwrap();
        assert_eq!((flights.title.as_str(), flights.x), ("Book flights", 999.0));
        assert_eq!(layout.nodes.len(), 3, "main, one subtask, the free node");
        assert_eq!(
            layout.connections.len(),
            1,
            "links to the deleted subtask are gone"
        );
    }

    #[test]
    fn only_free_nodes_can_be_removed() {
        let mut layout = sync(None, "T", &subs(&["S"]));
        let (main, sub) = (layout.nodes[0].id.clone(), layout.nodes[1].id.clone());
        assert!(!remove(&mut layout, &main));
        assert!(!remove(&mut layout, &sub));
        let free = add_free(&mut layout, 0.0, 0.0);
        connect(&mut layout, &main, &free);
        assert!(remove(&mut layout, &free));
        assert_eq!(layout.connections.len(), 1);
    }
}
