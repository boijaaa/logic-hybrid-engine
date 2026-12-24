module Main where
import Data.List (intercalate, sortOn, isPrefixOf)
import qualified Data.Map.Strict as M
import qualified Data.Set as S
import System.IO (hSetEncoding, stdin, stdout, utf8)

data Candidate = Candidate String String String [(String,String)] deriving (Show)
type Weights = M.Map String Int
split :: Char -> String -> [String]
split c s = case break (==c) s of (a,[]) -> [a];(a,_:b)->a:split c b
parseTag :: String -> (String,String)
parseTag s=case split ':' s of [a,b]->(a,b);_->error "invalid tag"
parseCandidate :: [String] -> Candidate
parseCandidate ["C",c,i,f,t]=Candidate c i f (map parseTag (split ',' t))
parseCandidate _=error "invalid candidate"
cKey :: Candidate -> (String,String)
cKey (Candidate c i _ _)=(c,i)
features :: Candidate -> S.Set String
features (Candidate _ _ focus tags) =
  S.fromList $ ["P:"++fst (head tags)] ++ ["L:"++l|(l,_)<-tags] ++
  ["O:"++o|(_,o)<-tags] ++ ["J:"++l++":"++o|(l,o)<-tags] ++
  ["S:changed"|fst (head tags)/=focus] ++
  ["M:multiple"|S.size (S.fromList (map fst tags))>1]
layerOnly :: String -> Bool
layerOnly x=any (`isPrefixOf` x) ["P:","L:","S:","M:"]
fit :: [Candidate] -> M.Map String String -> Weights
fit cs labels=M.fromListWith (+)
  [(f,if labels M.! c==i then 3 else -1)|x<-cs,let (c,i)=cKey x,f<-S.toList (features x)]
score :: Weights -> (String->Bool) -> Candidate -> Int
score w use c=sum [M.findWithDefault 0 f w | f<-S.toList (features c),use f]
render :: Weights -> Candidate -> String
render w x@(Candidate c i focus tags)=intercalate "\t"
  ["P",c,i,show (score w (const True) x),show (score w layerOnly x),
   if fst (head tags)==focus then "1" else "0",if fst (head tags)/=focus then "1" else "0"]
main :: IO ()
main=do
 hSetEncoding stdin utf8
 hSetEncoding stdout utf8
 raw<-getContents
 case map (split '\t') (lines raw) of
  ["FIT"]:rs->do
   let cs=map parseCandidate (filter ((=="C").head) rs)
       labels=M.fromList [(c,i)|["L",c,i]<-rs]
       w=fit cs labels
   putStr $ unlines [intercalate "\t" ["W",k,show v]|(k,v)<-M.toAscList w]
  ["PREDICT"]:rs->do
   let cs=map parseCandidate (filter ((=="C").head) rs)
       w=M.fromList [(k,read v)|["W",k,v]<-rs]
   putStr $ unlines $ map (render w) (sortOn cKey cs)
  _->error "invalid mode"
