"""Base class for the generated models (hand-written; the only non-generated model code).

Fields whose JSON name clashes with pydantic (``schema`` → ``schema_``) keep their contract name on the
wire: models serialise by alias by default and accept either name on input.
"""

from pydantic import BaseModel, ConfigDict


class ContractModel(BaseModel):
    model_config = ConfigDict(serialize_by_alias=True, validate_by_name=True, validate_by_alias=True)
