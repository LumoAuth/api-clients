# CrossAppAccessIssuer

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Id** | **int32** |  | 
**Issuer** | **string** |  | 
**JwksUri** | **NullableString** | null &#x3D; found through the issuer&#39;s metadata. | 
**AllowedClientId** | **NullableString** | Only assertions that name this client_id are accepted. | 
**AllowedRedeemingClientIds** | **[]string** | The clients that may redeem; [] &#x3D; every client with redemption on. | 
**SubjectMappingStrategy** | **string** | How the person of an assertion is found: email &#x3D; by verified email address. | [readonly] 
**Enabled** | **bool** |  | 
**CreatedAt** | **time.Time** |  | 

## Methods

### NewCrossAppAccessIssuer

`func NewCrossAppAccessIssuer(id int32, issuer string, jwksUri NullableString, allowedClientId NullableString, allowedRedeemingClientIds []string, subjectMappingStrategy string, enabled bool, createdAt time.Time, ) *CrossAppAccessIssuer`

NewCrossAppAccessIssuer instantiates a new CrossAppAccessIssuer object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewCrossAppAccessIssuerWithDefaults

`func NewCrossAppAccessIssuerWithDefaults() *CrossAppAccessIssuer`

NewCrossAppAccessIssuerWithDefaults instantiates a new CrossAppAccessIssuer object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetId

`func (o *CrossAppAccessIssuer) GetId() int32`

GetId returns the Id field if non-nil, zero value otherwise.

### GetIdOk

`func (o *CrossAppAccessIssuer) GetIdOk() (*int32, bool)`

GetIdOk returns a tuple with the Id field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetId

`func (o *CrossAppAccessIssuer) SetId(v int32)`

SetId sets Id field to given value.


### GetIssuer

`func (o *CrossAppAccessIssuer) GetIssuer() string`

GetIssuer returns the Issuer field if non-nil, zero value otherwise.

### GetIssuerOk

`func (o *CrossAppAccessIssuer) GetIssuerOk() (*string, bool)`

GetIssuerOk returns a tuple with the Issuer field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetIssuer

`func (o *CrossAppAccessIssuer) SetIssuer(v string)`

SetIssuer sets Issuer field to given value.


### GetJwksUri

`func (o *CrossAppAccessIssuer) GetJwksUri() string`

GetJwksUri returns the JwksUri field if non-nil, zero value otherwise.

### GetJwksUriOk

`func (o *CrossAppAccessIssuer) GetJwksUriOk() (*string, bool)`

GetJwksUriOk returns a tuple with the JwksUri field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetJwksUri

`func (o *CrossAppAccessIssuer) SetJwksUri(v string)`

SetJwksUri sets JwksUri field to given value.


### SetJwksUriNil

`func (o *CrossAppAccessIssuer) SetJwksUriNil(b bool)`

 SetJwksUriNil sets the value for JwksUri to be an explicit nil

### UnsetJwksUri
`func (o *CrossAppAccessIssuer) UnsetJwksUri()`

UnsetJwksUri ensures that no value is present for JwksUri, not even an explicit nil
### GetAllowedClientId

`func (o *CrossAppAccessIssuer) GetAllowedClientId() string`

GetAllowedClientId returns the AllowedClientId field if non-nil, zero value otherwise.

### GetAllowedClientIdOk

`func (o *CrossAppAccessIssuer) GetAllowedClientIdOk() (*string, bool)`

GetAllowedClientIdOk returns a tuple with the AllowedClientId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAllowedClientId

`func (o *CrossAppAccessIssuer) SetAllowedClientId(v string)`

SetAllowedClientId sets AllowedClientId field to given value.


### SetAllowedClientIdNil

`func (o *CrossAppAccessIssuer) SetAllowedClientIdNil(b bool)`

 SetAllowedClientIdNil sets the value for AllowedClientId to be an explicit nil

### UnsetAllowedClientId
`func (o *CrossAppAccessIssuer) UnsetAllowedClientId()`

UnsetAllowedClientId ensures that no value is present for AllowedClientId, not even an explicit nil
### GetAllowedRedeemingClientIds

`func (o *CrossAppAccessIssuer) GetAllowedRedeemingClientIds() []string`

GetAllowedRedeemingClientIds returns the AllowedRedeemingClientIds field if non-nil, zero value otherwise.

### GetAllowedRedeemingClientIdsOk

`func (o *CrossAppAccessIssuer) GetAllowedRedeemingClientIdsOk() (*[]string, bool)`

GetAllowedRedeemingClientIdsOk returns a tuple with the AllowedRedeemingClientIds field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAllowedRedeemingClientIds

`func (o *CrossAppAccessIssuer) SetAllowedRedeemingClientIds(v []string)`

SetAllowedRedeemingClientIds sets AllowedRedeemingClientIds field to given value.


### GetSubjectMappingStrategy

`func (o *CrossAppAccessIssuer) GetSubjectMappingStrategy() string`

GetSubjectMappingStrategy returns the SubjectMappingStrategy field if non-nil, zero value otherwise.

### GetSubjectMappingStrategyOk

`func (o *CrossAppAccessIssuer) GetSubjectMappingStrategyOk() (*string, bool)`

GetSubjectMappingStrategyOk returns a tuple with the SubjectMappingStrategy field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSubjectMappingStrategy

`func (o *CrossAppAccessIssuer) SetSubjectMappingStrategy(v string)`

SetSubjectMappingStrategy sets SubjectMappingStrategy field to given value.


### GetEnabled

`func (o *CrossAppAccessIssuer) GetEnabled() bool`

GetEnabled returns the Enabled field if non-nil, zero value otherwise.

### GetEnabledOk

`func (o *CrossAppAccessIssuer) GetEnabledOk() (*bool, bool)`

GetEnabledOk returns a tuple with the Enabled field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEnabled

`func (o *CrossAppAccessIssuer) SetEnabled(v bool)`

SetEnabled sets Enabled field to given value.


### GetCreatedAt

`func (o *CrossAppAccessIssuer) GetCreatedAt() time.Time`

GetCreatedAt returns the CreatedAt field if non-nil, zero value otherwise.

### GetCreatedAtOk

`func (o *CrossAppAccessIssuer) GetCreatedAtOk() (*time.Time, bool)`

GetCreatedAtOk returns a tuple with the CreatedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCreatedAt

`func (o *CrossAppAccessIssuer) SetCreatedAt(v time.Time)`

SetCreatedAt sets CreatedAt field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


