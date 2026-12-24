module Main where
import Data.Char (ord, isAscii, isAlphaNum, isAlpha)
import Data.List (sortOn, intercalate)
import Data.Ord (Down(..))
import qualified Data.Map.Strict as M
import qualified Data.Set as S
import System.IO (hSetEncoding, stdin, stdout, utf8)

type Term = String
type Step = Int
type Observation = (Step, S.Set Term)
type Structure = (M.Map Term Int, [Observation])
data Intervention = Intervention
  { term :: Term, score :: Int, witness :: Step, cue :: Term }
  deriving (Eq, Show)
data Projection = Projection Step [Intervention] [Intervention]

-- No story-specific dictionary, labels, target, or annotated intervention.
script :: Char -> Int
script c
  | (n >= 0x4e00 && n <= 0x9fff) || n == 0x3005 = 1
  | (n >= 0x30a1 && n <= 0x30fa) || n == 0x30fc = 2
  | isAscii c && isAlphaNum c = 3
  | otherwise = 0
  where n = ord c

abstract :: String -> S.Set Term
abstract = S.fromList . filter valid . chunks
  where
    chunks [] = []
    chunks (x:xs)
      | script x == 0 = chunks xs
      | otherwise = let (ys,zs) = span ((== script x) . script) xs
                    in (x:ys) : chunks zs
    valid x = length x >= 2 && (script (head x) /= 3 || any isAlpha x)

parse :: String -> Observation
parse line = case break (=='\t') line of
  (i,'\t':body) -> (read i, abstract (unescape body))
  _ -> error "invalid plot row"
  where
    unescape ('\\':'n':xs) = ' ' : unescape xs
    unescape (x:xs) = x : unescape xs
    unescape [] = []

empty :: Structure
empty = (M.empty, [])

preserve :: Structure -> Observation -> Structure
preserve (freq, docs) obs@(_, ts) =
  (S.foldl' (\m t -> M.insertWith (+) t 1 m) freq ts, obs:docs)

-- Each past observation is a hyperedge. Shared terms activate it;
-- remaining terms become candidate projections. All weights are generic.
explore :: Structure -> Observation -> [Intervention]
explore (freq, docs) (_, now) = take 8 $ sortOn (\x -> (Down (score x), term x)) ranked
  where
    df t = M.findWithDefault 0 t freq
    weight t = 100000 `div` (1 + df t)
    active = [ (i, ts, shared)
             | (i,ts) <- docs
             , let shared = S.intersection ts now
             , not (S.null shared) ]
    contributions = [ (t, (b, (b,i,c)))
                    | (i,ts,shared) <- active
                    , let c = head $ sortOn (\x -> (Down (weight x), x)) (S.toList shared)
                    , let b = sum (map weight (S.toList shared)) `div` max 1 (S.size ts)
                    , t <- S.toList (S.difference ts now), b > 0 ]
    merge (a,x) (b,y) = (a+b, max x y)
    totals = M.fromListWith merge contributions
    ranked = [ Intervention t (total `div` max 1 (df t)) i c
             | (t,(total,(_,i,c))) <- M.toList totals ]

baseline :: Structure -> Observation -> [Intervention]
baseline (freq, docs) (_,now) =
  take 8 $ sortOn (\x -> (Down (score x), term x))
  [ Intervention t n i "-"
  | (t,n) <- M.toList freq, not (S.member t now)
  , let i = maximum [j | (j,ts) <- docs, S.member t ts] ]

-- Lazy prefix traversal, strictly causal: no future text available to explore.
think :: [Observation] -> [Projection]
think = go empty
  where
    go _ [] = []
    go state (o@(i,_):os) =
      Projection i (explore state o) (baseline state o)
      : go (preserve state o) os

render :: Projection -> [String]
render (Projection i a b) =
  concat [rows "graph" a, rows "frequency" b]
  where rows method xs =
          [intercalate "\t" [show i,method,show rank,term x,show (score x),show (witness x),cue x]
          | (rank,x) <- zip [1::Int ..] xs]

main :: IO ()
main = do
  hSetEncoding stdin utf8
  hSetEncoding stdout utf8
  raw <- getContents
  putStr $ unlines $ concatMap render $ think $ map parse $ lines raw
