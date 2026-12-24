module Main where
import Data.List (intercalate, sort, sortOn)
import qualified Data.Set as S
import System.IO (hSetEncoding, stdin, stdout, utf8)

data Node = Node String String String deriving (Show)
data Edge = Edge { graph :: String, step :: Int, eid :: String, rel :: String, src :: String, dst :: String, pol :: String } deriving (Show)
data Job = Job String String String deriving (Show)
type Mapping = [(String,String)]
type Anchor = (Edge,Edge)

split :: Char -> String -> [String]
split c x = case break (==c) x of (a,[]) -> [a]; (a,_:b) -> a:split c b
parseNode :: [String] -> Node
parseNode ["N",g,n,k] = Node g n k
parseNode _ = error "invalid node"
parseEdge :: [String] -> Edge
parseEdge ["E",g,t,i,r,a,b,p] = Edge g (read t) i r a b p
parseEdge _ = error "invalid edge"
parseJob :: [String] -> Job
parseJob ["J",j,s,t] = Job j s t
parseJob _ = error "invalid job"

kind :: [Node] -> String -> String -> String
kind ns g n = head [k | Node g' n' k <- ns,g==g',n==n']
endpoints :: [Edge] -> [String]
endpoints es = S.toAscList $ S.fromList $ concat [[src e,dst e] | e <- es]
positive :: [Edge] -> [Edge]
positive = filter ((=="+").pol)

-- Enumerate injective typed partial maps, max four bound nodes.
maps :: [Node] -> String -> String -> [String] -> [String] -> [Mapping]
maps ns sg tg = go []
  where
    go m [] _ = [reverse m]
    go m (s:ss) ts = go m ss ts ++
      [ x | length m < 4, t <- ts, kind ns sg s == kind ns tg t,
        x <- go ((s,t):m) ss (filter (/=t) ts) ]

anchors :: [Edge] -> [Edge] -> Mapping -> [Anchor]
anchors se te m = [(a,b) | a<-positive se,b<-positive te,rel a==rel b,
                   lookup (src a) m==Just (src b),lookup (dst a) m==Just (dst b)]

connected :: Mapping -> [Anchor] -> Bool
connected [] _ = False
connected m as = let keys=S.fromList (map fst m)
                     links=[(src e,dst e) | (e,_) <- as]
                     reach seen = let more=S.union seen (S.fromList [v | (a,b)<-links,(u,v)<-[(a,b),(b,a)],S.member u seen])
                                  in if more==seen then seen else reach more
                 in reach (S.singleton (fst (head m)))==keys
properSubset :: Mapping -> Mapping -> Bool
properSubset a b = length a<length b && all (`elem` b) a

renderJob :: [Node] -> [Edge] -> Job -> [String]
renderJob ns es (Job j sg tg) = concatMap at [1..maximum (map step target)]
  where
    source=filter ((==sg).graph) es
    target=filter ((==tg).graph) es
    at t=let te=filter ((<=t).step) target
             eligible=[(m,as) | m<-maps ns sg tg (endpoints source) (endpoints te),
                       length m>=2,let as=anchors source te m,length as>=2,connected m as]
             maximal=[(m,as) | (m,as)<-eligible,not (any (properSubset m . fst) eligible)]
             proposals=[(m,as,e) | (m,as)<-maximal,e<-positive source,
                         let a=lookup (src e) m,let b=lookup (dst e) m,
                         (a/=Nothing || b/=Nothing),
                         not (any ((==eid e).eid.fst) as)]
             format (m,as,e)=let dest n=maybe ("new:"++n) id (lookup n m)
                                 k=if lookup (src e) m/=Nothing && lookup (dst e) m/=Nothing then "COMPLETE" else "EXTEND"
                             in intercalate "\t" ["D",j,show t,intercalate "," [a++":"++b | (a,b)<-sort m],
                                  intercalate "," (sort [eid a++":"++eid b | (a,b)<-as]),
                                  eid e,k,rel e,dest (src e),dest (dst e)]
         in intercalate "\t" ["T",j,show t,show (length maximal),show (length proposals)] :
              sortOn id (map format proposals)

main :: IO ()
main = do
  hSetEncoding stdin utf8
  hSetEncoding stdout utf8
  raw<-getContents
  let rs=map (split '\t') (lines raw)
      ns=map parseNode (filter ((=="N").head) rs)
      es=map parseEdge (filter ((=="E").head) rs)
      js=map parseJob (filter ((=="J").head) rs)
      jobId (Job j _ _)=j
  putStr $ unlines $ concatMap (renderJob ns es) (sortOn jobId js)
