use std::io;

use io::Read;

use serde::Deserialize;
use serde::Serialize;

use petgraph::graph::NodeIndex;
use petgraph::graph::UnGraph;

use petgraph::dot::Config;
use petgraph::dot::Dot;

#[derive(Serialize, Deserialize, Debug)]
pub struct BasicNode {
    pub name: String,
    pub id: u32,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct BasicGraph {
    pub nodes: Vec<BasicNode>,
    pub edges: Vec<[u32; 2]>,
}

impl BasicGraph {
    pub fn into_ungraph(self) -> Result<UnGraph<BasicNode, ()>, io::Error> {
        let ncnt: usize = self.nodes.len();
        let ecnt: usize = self.edges.len();

        let mut ret = UnGraph::with_capacity(ncnt, ecnt);

        let indices: Vec<NodeIndex<_>> = self.nodes.into_iter().map(|n| ret.add_node(n)).collect();

        for [src, dst] in self.edges {
            let onis: Option<&NodeIndex<_>> = indices.get(src as usize);
            let nis: &NodeIndex<_> = onis.ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("edge src out of bounds: {src}"),
                )
            })?;
            let onid: Option<&NodeIndex<_>> = indices.get(dst as usize);
            let nid: &NodeIndex<_> = onid.ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("edge dst out of bounds: {dst}"),
                )
            })?;

            ret.add_edge(*nis, *nid, ());
        }

        Ok(ret)
    }

    /// Converts to the dot string.
    ///
    /// # Examples
    ///
    /// ```
    /// use rs_jsons2pgraph::BasicGraph;
    /// use rs_jsons2pgraph::parse_json;
    ///
    /// let bg: BasicGraph = parse_json(r#"{
    ///     "nodes": [
    ///         {"name":"Root","id":42},
    ///         {"name":"Asia","id":634}
    ///     ],
    ///     "edges": [
    ///         [0,1]
    ///     ]
    /// }"#.as_bytes()).unwrap();
    ///
    /// let dot: String = bg.into_dot().unwrap();
    /// assert!(0 < dot.len());
    /// ```
    pub fn into_dot(self) -> Result<String, io::Error> {
        let ug: UnGraph<_, _> = self.into_ungraph()?;
        let dt: Dot<&UnGraph<BasicNode, ()>> = Dot::with_config(&ug, &[Config::EdgeNoLabel]);
        Ok(format!("{dt:#?}"))
    }
}

pub fn parse_json(j: &[u8]) -> Result<BasicGraph, io::Error> {
    serde_json::from_slice(j).map_err(io::Error::other)
}

pub fn json2graph2dot(j: &[u8]) -> Result<String, io::Error> {
    let bg: BasicGraph = parse_json(j)?;
    bg.into_dot()
}

pub const MAX_JSON_SIZE_DEFAULT: u32 = 1048576;

pub struct Cfg {
    pub max_json_size: u32,
}

impl Default for Cfg {
    fn default() -> Self {
        Self {
            max_json_size: MAX_JSON_SIZE_DEFAULT,
        }
    }
}

impl Cfg {
    pub fn rdr2json<R>(&self, rdr: R) -> Result<Vec<u8>, io::Error>
    where
        R: Read,
    {
        let mut taken = rdr.take(self.max_json_size.into());
        let mut buf = vec![];
        taken.read_to_end(&mut buf)?;
        Ok(buf)
    }
}

pub fn dot2stdout(dot: String) -> Result<(), io::Error> {
    println!("{dot}");
    Ok(())
}

impl Cfg {
    pub fn stdin2json2graph2dot2stdout(&self) -> Result<(), io::Error> {
        let input: Vec<u8> = self.rdr2json(io::stdin().lock())?;
        let dot: String = json2graph2dot(&input)?;
        dot2stdout(dot)
    }
}
