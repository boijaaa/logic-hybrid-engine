module Main where
import Data.List (intercalate, sort)
import qualified Data.Set as S
import System.IO (hSetEncoding, stdin, stdout, utf8)

type Ref = String
type Predicate = String
data Atom = Atom { cid :: String, step :: Int, ref :: Ref, subjectRole :: String
                 , predicate :: Predicate, objectRole :: String, polarity :: String }
                 deriving (Show)
data Seed = Seed String [Predicate] deriving (Show)
data TokenPolicy = Retain | Drop deriving (Eq)
data Projection = Projection String Int [Predicate] [String] [Ref]

split :: Char -> String -> [String]
split c x = case break (== c) x of
  (a,[]) -> [a]
  (a,_:b) -> a:split c b

parseAtom :: [String] -> Atom
parseAtom ["P",c,t,r,s,p,o,v] = Atom c (read t) r s p o v
parseAtom _ = error "invalid atom"

parseSeed :: [String] -> Seed
parseSeed ["Q",c,ps] = Seed c (split ',' ps)
parseSeed _ = error "invalid seed"

signature :: Atom -> String
signature a = intercalate "/" [subjectRole a,predicate a,objectRole a,polarity a]

-- A seed is only a required structural conjunction, not a claim of logical entailment.
-- Ownership, real subject/object identity, time scope and evidence never enter this function.
project :: TokenPolicy -> Seed -> [Atom] -> [Projection]
project policy (Seed c required) allAtoms =
  [ let past = filter ((<= n) . step) relevant
        missing = filter (\p -> not $ any ((== p) . predicate) past) required
        chosen = filter (\a -> predicate a `elem` required) past
        sk = S.toAscList (S.fromList (map signature chosen))
        ids = if policy == Retain then sort (map ref chosen) else []
    in Projection c n missing sk ids
  | n <- [1 .. maximum (0 : map step relevant)] ]
  where relevant = filter ((== c) . cid) allAtoms

render :: Projection -> String
render (Projection c t missing sk ids) =
  intercalate "\t" [c,show t,if null missing then "READY" else "DEFERRED",
                    join missing,join sk,join ids]
  where join [] = "-"
        join xs = intercalate "," xs

main :: IO ()
main = do
  hSetEncoding stdin utf8
  hSetEncoding stdout utf8
  raw <- getContents
  case map (split '\t') (lines raw) of
    ("MODE":[m]):rows -> do
      let policy = case m of
            "retain" -> Retain
            "drop" -> Drop
            _ -> error "invalid mode"
          atoms = map parseAtom (filter ((== "P") . head) rows)
          seeds = map parseSeed (filter ((== "Q") . head) rows)
      putStr $ unlines [render r | seed <- seeds, r <- project policy seed atoms]
    _ -> error "missing mode"
