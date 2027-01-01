# UpdateExternalUserIssuerResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Data** | Pointer to **map[string]interface{}** | A registration: id, name, issuer, keySource (jwks, jwks_uri or metadata), jwks, jwksUri, audiences, authorizedParties, requiredClaims, agentIds, scopes, maxTokenAgeSeconds, tokenLifetimeSeconds, maxUsers, users (accounts created so far), displayClaim, enabled, createdAt, updatedAt. | [optional] 
**Changed** | Pointer to **[]string** |  | [optional] 
**RevokedTokens** | Pointer to **int32** |  | [optional] 

## Methods

### NewUpdateExternalUserIssuerResponse

`func NewUpdateExternalUserIssuerResponse() *UpdateExternalUserIssuerResponse`

NewUpdateExternalUserIssuerResponse instantiates a new UpdateExternalUserIssuerResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewUpdateExternalUserIssuerResponseWithDefaults

`func NewUpdateExternalUserIssuerResponseWithDefaults() *UpdateExternalUserIssuerResponse`

NewUpdateExternalUserIssuerResponseWithDefaults instantiates a new UpdateExternalUserIssuerResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetData

`func (o *UpdateExternalUserIssuerResponse) GetData() map[string]interface{}`

GetData returns the Data field if non-nil, zero value otherwise.

### GetDataOk

`func (o *UpdateExternalUserIssuerResponse) GetDataOk() (*map[string]interface{}, bool)`

GetDataOk returns a tuple with the Data field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetData

`func (o *UpdateExternalUserIssuerResponse) SetData(v map[string]interface{})`

SetData sets Data field to given value.

### HasData

`func (o *UpdateExternalUserIssuerResponse) HasData() bool`

HasData returns a boolean if a field has been set.

### GetChanged

`func (o *UpdateExternalUserIssuerResponse) GetChanged() []string`

GetChanged returns the Changed field if non-nil, zero value otherwise.

### GetChangedOk

`func (o *UpdateExternalUserIssuerResponse) GetChangedOk() (*[]string, bool)`

GetChangedOk returns a tuple with the Changed field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetChanged

`func (o *UpdateExternalUserIssuerResponse) SetChanged(v []string)`

SetChanged sets Changed field to given value.

### HasChanged

`func (o *UpdateExternalUserIssuerResponse) HasChanged() bool`

HasChanged returns a boolean if a field has been set.

### GetRevokedTokens

`func (o *UpdateExternalUserIssuerResponse) GetRevokedTokens() int32`

GetRevokedTokens returns the RevokedTokens field if non-nil, zero value otherwise.

### GetRevokedTokensOk

`func (o *UpdateExternalUserIssuerResponse) GetRevokedTokensOk() (*int32, bool)`

GetRevokedTokensOk returns a tuple with the RevokedTokens field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRevokedTokens

`func (o *UpdateExternalUserIssuerResponse) SetRevokedTokens(v int32)`

SetRevokedTokens sets RevokedTokens field to given value.

### HasRevokedTokens

`func (o *UpdateExternalUserIssuerResponse) HasRevokedTokens() bool`

HasRevokedTokens returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


