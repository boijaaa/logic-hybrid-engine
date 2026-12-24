module Main where
import Data.List (intercalate, sortOn)
import qualified Data.Set as S
import System.IO (hSetEncoding, stdin, stdout, utf8)

type Node = String
type Ref = String
data Edge = Edge { ec :: String, et :: Int, er :: Ref, rel :: String,
                   src :: Node, dst :: Node, pol :: String } deriving (Show)
data Path = Path { relation :: String, nodes :: [Node], proof :: [Ref] } deriving (Eq, Ord, Show)

split :: Char -> String -> [String]
split c x = case break (== c) x of
  (a,[]) -> [a]
  (a,_:b) -> a:split c b

parse :: String -> Edge
parse line = case split '\t' line of
  [c,t,r,k,a,b,v] -> Edge c (read t) r k a b v
  _ -> error "invalid edge"

-- Only explicitly transitive relation types are composed.
-- There is no target proposition or expected next plot.
paths :: [Edge] -> [Path]
paths edges = S.toAscList $ S.fromList $ concatMap extend starts
  where
    eligible = filter (\e -> pol e=="+" && rel e `elem` ["implies","requires"] && src e /= dst e) edges
    starts = [Path (rel e) [src e,dst e] [er e] | e <- eligible]
    extend p = let next = [Path (relation p) (nodes p ++ [dst e]) (proof p ++ [er e])
                         | e <- eligible, rel e == relation p, src e == last (nodes p),
                           dst e `notElem` nodes p]
                   further = if length (proof p) < 4 then concatMap extend next else []
               in (if length (proof p)>=2 then [p] else []) ++ further

project :: [Edge] -> String -> [String]
project edges c = concatMap at [1..maximum (map et local)]
  where
    local = filter ((==c) . ec) edges
    at t = let past=filter ((<=t) . et) local
               ps=sortOn (\p -> (relation p,head (nodes p),last (nodes p),proof p)) (paths past)
               render p=intercalate "\t" ["D",c,show t,relation p,head (nodes p),last (nodes p),intercalate "," (proof p)]
           in intercalate "\t" ["T",c,show t,show (length ps)] : map render ps

main :: IO ()
main=do
  hSetEncoding stdin utf8
  hSetEncoding stdout utf8
  raw<-getContents
  let es=map parse (lines raw)
      cs=S.toAscList (S.fromList (map ec es))
  putStr $ unlines $ concatMap (project es) cs
